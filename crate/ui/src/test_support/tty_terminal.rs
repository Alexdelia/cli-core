use std::num::NonZeroU16;
use std::path::Path;

use super::screen::SCROLLBACK_ROW_COUNT;
use super::solo::Solo;
use crate::core_theme::THEME;
use crate::event::{Event, Record};
use crate::glyph::GlyphMode;
use crate::projection::{Sink, Tty};

pub(crate) fn frame_text_list(glyph: GlyphMode, record_list: &[Record]) -> Vec<String> {
	solo_frame_text_list(Solo::new(Tty::new(&THEME, glyph, true)), record_list)
}

fn solo_frame_text_list(mut tty: Solo<Tty>, record_list: &[Record]) -> Vec<String> {
	record_list
		.iter()
		.map(|record| {
			let frame = tty.apply(record);
			assert!(frame.0.iter().all(|&(sink, _)| sink == Sink::Stdout));
			frame.0.into_iter().map(|(_, text)| text).collect()
		})
		.collect()
}

fn size(row_count: u16, col_count: u16) -> (NonZeroU16, NonZeroU16) {
	(
		NonZeroU16::new(row_count).unwrap(),
		NonZeroU16::new(col_count).unwrap(),
	)
}

pub(crate) fn terminal(
	glyph: GlyphMode,
	row_count: u16,
	col_count: u16,
	record_list: &[Record],
) -> vt100::Parser {
	let run_dir = tempfile::tempdir().unwrap();
	terminal_in(run_dir.path(), glyph, (row_count, col_count), record_list)
}

pub(crate) fn terminal_in(
	run_dir: &Path,
	glyph: GlyphMode,
	(row_count, col_count): (u16, u16),
	record_list: &[Record],
) -> vt100::Parser {
	let (row_nonzero, col_nonzero) = size(row_count, col_count);
	let mut parser = vt100::Parser::new(row_nonzero, col_nonzero, SCROLLBACK_ROW_COUNT);
	let frame_list = solo_frame_text_list(
		Solo::in_dir(Tty::new(&THEME, glyph, true), run_dir),
		record_list,
	);
	for (record, text) in record_list.iter().zip(frame_list) {
		if let Event::Resized(new_size) = record.event {
			let (new_row_count, new_col_count) = size(new_size.rows, new_size.cols);
			parser.set_size(new_row_count, new_col_count);
		}
		parser.process(text.as_bytes());
	}
	parser
}

pub(crate) fn ascii_terminal(
	row_count: u16,
	col_count: u16,
	record_list: &[Record],
) -> vt100::Parser {
	terminal(GlyphMode::Ascii, row_count, col_count, record_list)
}

fn without_escape(text: &str) -> String {
	let mut kept = String::new();
	let mut in_escape = false;
	for character in text.chars() {
		if character == '\x1b' {
			in_escape = true;
		} else if in_escape {
			in_escape = !character.is_ascii_alphabetic();
		} else {
			kept.push(character);
		}
	}
	kept
}

pub(crate) fn live_frame_count(text_list: &[String], start_line: &str) -> usize {
	text_list
		.iter()
		.filter(|text| without_escape(text).contains(start_line))
		.count()
}
