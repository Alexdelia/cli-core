use std::fmt;

use dialoguer::theme::Theme as DialoguerTheme;
use fuzzy_matcher::FuzzyMatcher as _;
use fuzzy_matcher::skim::SkimMatcherV2;

use super::confirm_row::confirm_row;
use super::outcome::confirmed_outcome;
use super::pick_list::PickList;
use super::query_line::query_line;
use crate::console::Mode;
use crate::event::Stream;
use crate::fragment::Fragment;
use crate::glyph::GlyphMode;
use crate::layout;
use crate::serializer::Serializer;
use crate::theme::Theme;

pub(crate) struct PromptTheme {
	col_count: Option<usize>,
	color: bool,
	glyph: GlyphMode,
	pick_list: PickList,
	question: Vec<Fragment>,
	serializer: Box<dyn Serializer>,
	theme: &'static Theme,
}

impl PromptTheme {
	pub(crate) fn confirming(
		mode: Mode,
		question: Vec<Fragment>,
		col_count: Option<usize>,
	) -> Self {
		Self::new(mode, question, PickList::default(), col_count)
	}

	pub(crate) fn key_list(&self) -> &[String] {
		self.pick_list.key_list()
	}

	fn new(
		mode: Mode,
		question: Vec<Fragment>,
		pick_list: PickList,
		col_count: Option<usize>,
	) -> Self {
		Self {
			col_count: col_count.filter(|_| mode.color_on(Stream::Stderr)),
			color: mode.color_on(Stream::Stderr),
			glyph: mode.glyph_on(Stream::Stderr),
			pick_list,
			question,
			serializer: mode.serializer(Stream::Stderr),
			theme: mode.theme,
		}
	}

	pub(crate) fn picking(mode: Mode, item_list: &[Fragment], col_count: usize) -> Self {
		let pick_list = PickList::new(
			item_list,
			mode.theme,
			mode.glyph_on(Stream::Stderr),
			col_count,
		);
		Self::new(mode, Vec::new(), pick_list, None)
	}
}

impl DialoguerTheme for PromptTheme {
	fn format_confirm_prompt(
		&self,
		f: &mut dyn fmt::Write,
		_prompt: &str,
		_default: Option<bool>,
	) -> fmt::Result {
		let row = confirm_row(&self.question, self.theme, self.glyph, self.col_count);
		f.write_str(&self.serializer.line(&row))
	}

	fn format_confirm_prompt_selection(
		&self,
		f: &mut dyn fmt::Write,
		_prompt: &str,
		selection: Option<bool>,
	) -> fmt::Result {
		let outcome = confirmed_outcome(&self.question, &Ok(selection.unwrap_or(false)));
		f.write_str(
			&self
				.serializer
				.line(&layout::question(&outcome.unwrap_or_default())),
		)
	}

	fn format_fuzzy_select_prompt(
		&self,
		f: &mut dyn fmt::Write,
		_prompt: &str,
		search_term: &str,
		bytes_pos: usize,
	) -> fmt::Result {
		f.write_str(
			&self
				.serializer
				.line(&query_line(search_term, bytes_pos, self.color)),
		)
	}

	fn format_fuzzy_select_prompt_item(
		&self,
		f: &mut dyn fmt::Write,
		text: &str,
		active: bool,
		highlight_matches: bool,
		matcher: &SkimMatcherV2,
		search_term: &str,
	) -> fmt::Result {
		let highlight_list = highlight_matches
			.then(|| matcher.fuzzy_indices(text, search_term))
			.flatten()
			.map_or_default(|(_score, index_list)| index_list);
		self.pick_list
			.line(text, active, &highlight_list)
			.map_or(Ok(()), |line| f.write_str(&self.serializer.line(&line)))
	}

	fn format_input_prompt_selection(
		&self,
		_f: &mut dyn fmt::Write,
		_prompt: &str,
		_selection: &str,
	) -> fmt::Result {
		Ok(())
	}
}
