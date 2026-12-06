use super::truncate::{truncate, width};
use crate::leaf::Leaf as _;
use crate::render::{render_fragment, render_line};
use crate::resource::{Command, separator};
use crate::serializer::{Ansi, Serializer as _};
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::styled_line::StyledLine;

pub(super) fn fit_line(serializer: &Ansi, line: &StyledLine, col_count: Option<usize>) -> String {
	let Some(fitting_width) = col_count else {
		return serializer.line(line);
	};
	let group_list = render_line(line, serializer.theme(), serializer.glyph());
	if group_width(&group_list) <= fitting_width {
		return serializer.span_line(&flat(group_list), line.tone);
	}
	command_cut(&group_list, fitting_width, serializer).map_or_else(
		|| {
			truncate(
				&serializer.span_line(&flat(group_list), line.tone),
				fitting_width,
			)
		},
		|cut| serializer.span_line(&cut, line.tone),
	)
}

fn flat(group_list: Vec<ShownGroup>) -> Vec<ShownSpan> {
	group_list
		.into_iter()
		.flat_map(ShownGroup::into_span_list)
		.collect()
}

fn command_cut(
	group_list: &[ShownGroup],
	col_count: usize,
	serializer: &Ansi,
) -> Option<Vec<ShownSpan>> {
	let (index, command) = group_list
		.iter()
		.enumerate()
		.find(|entry| entry.1.path() == Some(Command::PATH))?;
	let before = group_list.get(..index).unwrap_or_default();
	let after = group_list
		.get(index.saturating_add(1)..)
		.unwrap_or_default();
	let look = command.span_list().first()?;
	let char_list: Vec<char> = command
		.span_list()
		.iter()
		.flat_map(|span| span.text().chars())
		.collect();
	let ellipsis = render_fragment(
		separator::ellipsis(),
		serializer.theme(),
		serializer.glyph(),
	)
	.into_span_list();
	let cut_at = |kept: usize| {
		let shortened = look.with_text(char_list.iter().take(kept).collect());
		before
			.iter()
			.flat_map(ShownGroup::span_list)
			.chain([&shortened])
			.chain(&ellipsis)
			.chain(after.iter().flat_map(ShownGroup::span_list))
			.filter(|span| !span.text().is_empty())
			.cloned()
			.collect::<Vec<ShownSpan>>()
	};
	let kept_count_list: Vec<usize> = (0..char_list.len()).collect();
	let fitting_count =
		kept_count_list.partition_point(|&kept| span_width(&cut_at(kept)) <= col_count);
	fitting_count.checked_sub(1).map(cut_at)
}

fn group_width(group_list: &[ShownGroup]) -> usize {
	width(
		group_list
			.iter()
			.flat_map(ShownGroup::span_list)
			.flat_map(|span| span.text().chars()),
	)
}

fn span_width(span_list: &[ShownSpan]) -> usize {
	width(span_list.iter().flat_map(|span| span.text().chars()))
}
