use std::collections::HashMap;

use super::pick_key::pick_key_list;
use super::pick_row::{POINTER_WIDTH, PickRow};
use crate::fragment::Fragment;
use crate::glyph::GlyphMode;
use crate::styled_line::StyledLine;
use crate::theme::Theme;

#[derive(Default)]
pub(crate) struct PickList {
	key_list: Vec<String>,
	row_list: Vec<PickRow>,
	row_of_key: HashMap<String, usize>,
	width: usize,
}

impl PickList {
	pub(crate) fn key_list(&self) -> &[String] {
		&self.key_list
	}

	pub(crate) fn line(&self, key: &str, active: bool, matched: &[usize]) -> Option<StyledLine> {
		self.row_of_key
			.get(key)
			.and_then(|&row| self.row_list.get(row))
			.map(|row| row.line(active, matched, self.width))
	}

	pub(crate) fn new(
		item_list: &[Fragment],
		theme: &'static Theme,
		glyph: GlyphMode,
		col_count: usize,
	) -> Self {
		let width = col_count.saturating_sub(POINTER_WIDTH);
		let row_list: Vec<PickRow> = item_list
			.iter()
			.map(|item| PickRow::new(item, theme, glyph))
			.collect();
		let text_list: Vec<String> = row_list.iter().map(PickRow::text).collect();
		let key_list = pick_key_list(&text_list, width);
		let row_of_key = key_list
			.iter()
			.enumerate()
			.map(|(row, key)| (key.clone(), row))
			.collect();
		Self {
			key_list,
			row_list,
			row_of_key,
			width,
		}
	}
}
