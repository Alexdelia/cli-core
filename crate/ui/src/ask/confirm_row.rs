use std::slice;

use crate::cell_width::cell_width;
use crate::fragment::Fragment;
use crate::glyph::GlyphMode;
use crate::layout;
use crate::piece::Piece;
use crate::render::{render_fragment, render_line};
use crate::resource::separator;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::shown_text::ShownText;
use crate::styled_line::StyledLine;
use crate::theme::Theme;
use crate::tone::Tone;

const CHOICE_GROUP_COUNT: usize = 2;
const SPACE_BEFORE_CHOICE_WIDTH: usize = 1;

pub(crate) fn confirm_row(
	question: &[Fragment],
	theme: &'static Theme,
	glyph: GlyphMode,
	col_count: Option<usize>,
) -> StyledLine {
	let full = layout::confirm_prompt(question);
	let Some(column_limit) = col_count else {
		return full;
	};
	let group_list = render_line(&full, theme, glyph);
	if width(&group_list) <= column_limit {
		return full;
	}
	let ellipsis = render_fragment(separator::ellipsis(), theme, glyph);
	StyledLine {
		piece_list: vec![Piece::Shown(ShownText::new(cut_row(
			&group_list,
			ellipsis,
			column_limit,
		)))],
		tone: Tone::Normal,
	}
}

fn cut_row(group_list: &[ShownGroup], ellipsis: ShownGroup, col_count: usize) -> Vec<ShownGroup> {
	let (head, choice) = group_list.split_at(group_list.len().saturating_sub(CHOICE_GROUP_COUNT));
	let reserved = width(choice)
		.saturating_add(width(slice::from_ref(&ellipsis)))
		.saturating_add(SPACE_BEFORE_CHOICE_WIDTH);
	let cut_question = head.split_last().zip(col_count.checked_sub(reserved)).map(
		|((space, question_part), budget)| {
			let mut kept = cut(question_part, budget);
			kept.extend([ellipsis, space.clone()]);
			kept
		},
	);
	cut_question
		.unwrap_or_default()
		.into_iter()
		.chain(choice.iter().cloned())
		.collect()
}

fn cut(group_list: &[ShownGroup], budget: usize) -> Vec<ShownGroup> {
	let mut column = 0;
	let mut kept_list = Vec::new();
	for group in group_list {
		let (span_list, complete) = cut_span_list(group.span_list(), budget, &mut column);
		if !span_list.is_empty() {
			kept_list.push(group.with_span_list(span_list));
		}
		if !complete {
			break;
		}
	}
	kept_list
}

fn cut_span_list(
	span_list: &[ShownSpan],
	budget: usize,
	column: &mut usize,
) -> (Vec<ShownSpan>, bool) {
	let mut kept_list = Vec::new();
	for span in span_list {
		let text = cut_text(span.text(), budget, column);
		let complete = text.len() == span.text().len();
		if !text.is_empty() {
			kept_list.push(span.with_text(text));
		}
		if !complete {
			return (kept_list, false);
		}
	}
	(kept_list, true)
}

fn cut_text(text: &str, budget: usize, column: &mut usize) -> String {
	let mut kept = String::new();
	for character in text.chars() {
		let next = column.saturating_add(cell_width(character, *column));
		if next > budget {
			break;
		}
		*column = next;
		kept.push(character);
	}
	kept
}

fn width(group_list: &[ShownGroup]) -> usize {
	group_list
		.iter()
		.flat_map(ShownGroup::span_list)
		.flat_map(|span| span.text().chars())
		.fold(0, |column, character| {
			column.saturating_add(cell_width(character, column))
		})
}
