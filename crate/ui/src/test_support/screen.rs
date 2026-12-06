use std::num::NonZeroU16;

use crate::cell_width::cell_width;
use crate::event::TerminalSize;

pub const SCROLLBACK_ROW_COUNT: usize = 1000;

#[must_use]
pub fn cursor_hidden(byte_list: &[u8]) -> bool {
	let mut parser = vt100::Parser::new(NonZeroU16::MIN, NonZeroU16::MIN, 0);
	parser.process(byte_list);
	parser.screen().hide_cursor()
}

#[must_use]
pub fn visible(parser: &vt100::Parser) -> Vec<String> {
	let col_count = parser.screen().size().1.get();
	let mut row_list: Vec<String> = parser.screen().rows(0, col_count).collect();
	while row_list.last().is_some_and(String::is_empty) {
		let _blank = row_list.pop();
	}
	row_list
}

pub fn history(parser: &mut vt100::Parser) -> Vec<String> {
	let col_count = parser.screen().size().1.get();
	parser.screen_mut().set_scrollback(usize::MAX);
	let depth = parser.screen().scrollback();
	let mut row_list = Vec::new();
	for offset in (1..=depth).rev() {
		parser.screen_mut().set_scrollback(offset);
		row_list.extend(parser.screen().rows(0, col_count).take(1));
	}
	parser.screen_mut().set_scrollback(0);
	row_list.extend(visible(parser));
	row_list
}

pub fn history_cell_fgcolor(
	parser: &mut vt100::Parser,
	row: u16,
	col: u16,
) -> Option<vt100::Color> {
	parser.screen_mut().set_scrollback(usize::MAX);
	let color = parser.screen().cell(row, col).map(vt100::Cell::fgcolor);
	parser.screen_mut().set_scrollback(0);
	color
}

#[must_use]
pub fn wrapped_row_list(line: &str, col_count: usize) -> Vec<String> {
	let char_list: Vec<char> = expand_tab(line).chars().collect();
	if char_list.is_empty() {
		return vec![String::new()];
	}
	char_list
		.chunks(col_count.max(1))
		.map(|chunk| chunk.iter().collect())
		.collect()
}

#[must_use]
pub fn expand_tab(line: &str) -> String {
	let mut expanded = String::new();
	for character in line.chars() {
		if character == '\t' {
			let gap = cell_width(character, expanded.chars().count());
			expanded.push_str(&" ".repeat(gap));
		} else {
			expanded.push(character);
		}
	}
	expanded
}

#[must_use]
pub fn history_in(size: TerminalSize, byte_list: &[u8]) -> Option<Vec<String>> {
	NonZeroU16::new(size.rows)
		.zip(NonZeroU16::new(size.cols))
		.map(|(row_count, col_count)| {
			let mut parser = vt100::Parser::new(row_count, col_count, SCROLLBACK_ROW_COUNT);
			parser.process(byte_list);
			history(&mut parser)
		})
}
