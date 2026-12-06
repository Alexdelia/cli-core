use super::query_line::query_line;
use crate::glyph::GlyphMode;
use crate::test_support::shown::{ansi_line, markup_line, plain_line};

fn ansi(query: &str, caret_byte: usize) -> String {
	ansi_line(GlyphMode::Ascii, &query_line(query, caret_byte, true))
}

#[test]
fn caret_is_a_reverse_cell_on_the_char_under_it() {
	assert_eq!(ansi("seq", 1), "s\x1b[7me\x1b[0mq");
	assert_eq!(ansi("seq", 0), "\x1b[7ms\x1b[0meq");
}

#[test]
fn caret_at_the_end_is_a_reverse_space() {
	assert_eq!(ansi("seq", 3), "seq\x1b[7m \x1b[0m");
	assert_eq!(ansi("", 0), "\x1b[7m \x1b[0m");
}

#[test]
fn caret_is_a_bar_without_color() {
	assert_eq!(plain_line(&query_line("seq", 1, false)), "s|eq");
	assert_eq!(plain_line(&query_line("seq", 3, false)), "seq|");
	assert_eq!(markup_line(&query_line("seq", 1, false)), "s{prompt}|{/}eq");
}

#[test]
fn caret_on_a_wide_char_covers_it_whole() {
	assert_eq!(ansi("a\u{e9}b", 1), "a\x1b[7m\u{e9}\x1b[0mb");
}
