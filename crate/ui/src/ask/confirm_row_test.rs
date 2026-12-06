use std::path::Path;

use super::confirm_row::confirm_row;
use crate::glyph::GlyphMode;
use crate::resource::{self, path};
use crate::test_support::shown::plain_line;
use crate::{Ansi, Fragment, Serializer as _, THEME, label};

const CHOICE: &str = "[y/N] ";
const FULL: &str = "close demo-application-web of develop [y/N] ";

fn question() -> Vec<Fragment> {
	vec![
		resource::label(label!("close")),
		resource::label(label!("demo-application-web")),
		resource::label(label!("of")),
		resource::label(label!("develop")),
	]
}

fn shown_with(question: &[Fragment], glyph: GlyphMode, col_count: Option<usize>) -> String {
	plain_line(&confirm_row(question, &THEME, glyph, col_count))
}

fn shown(col_count: usize) -> String {
	shown_with(&question(), GlyphMode::Ascii, Some(col_count))
}

#[test]
fn confirm_row_keeps_its_choice_on_a_narrow_terminal() {
	assert_eq!(FULL.len(), 44);
	assert_eq!(shown(49), FULL);
	assert_eq!(shown(44), FULL);
	assert_eq!(shown(43), "close demo-application-web of dev... [y/N] ");
	assert_eq!(shown(11), "c... [y/N] ");
	assert_eq!(shown(10), "... [y/N] ");
}

#[test]
fn terminal_narrower_than_the_choice_and_an_ellipsis_shows_the_choice_alone() {
	for col_count in [9, 6, 5, 1, 0] {
		assert_eq!(shown(col_count), CHOICE);
	}
}

#[test]
fn unknown_width_keeps_the_whole_row() {
	assert_eq!(shown_with(&question(), GlyphMode::Ascii, None), FULL);
}

#[test]
fn empty_question_is_the_choice_alone() {
	assert_eq!(shown_with(&[], GlyphMode::Ascii, Some(3)), CHOICE);
}

#[test]
fn wide_character_never_straddles_the_cut() {
	let question = [path::file(Path::new("\u{4e2d}\u{4e2d}\u{4e2d}\u{4e2d}"))];
	assert_eq!(
		shown_with(&question, GlyphMode::Ascii, Some(14)),
		"\u{4e2d}\u{4e2d}... [y/N] "
	);
	assert_eq!(
		shown_with(&question, GlyphMode::Ascii, Some(13)),
		"\u{4e2d}... [y/N] "
	);
}

#[test]
fn ellipsis_is_dim_and_choice_keeps_its_colors() {
	let row = Ansi::new(&THEME, GlyphMode::Ascii, true).line(&confirm_row(
		&question(),
		&THEME,
		GlyphMode::Ascii,
		Some(30),
	));
	assert!(row.contains("\x1b[2m...\x1b[0m"), "{row:?}");
	assert!(
		row.ends_with("[\x1b[32m\x1b[1my\x1b[0m/\x1b[31m\x1b[1mN\x1b[0m] "),
		"{row:?}"
	);
}

#[test]
fn nerd_mode_uses_the_one_cell_theme_ellipsis() {
	assert_eq!(
		shown_with(&question(), GlyphMode::Nerd, Some(30)),
		"close demo-application\u{2026} [y/N] "
	);
}
