use std::path::Path;

use super::pick_row::PickRow;
use crate::glyph::GlyphMode;
use crate::resource::tool::git;
use crate::resource::{self, path};
use crate::test_support::demo_leaf::DemoLeaf;
use crate::test_support::shown::{markup_line, plain_line};
use crate::{Ansi, Fragment, Serializer as _, THEME, label};

const WIDE: usize = 78;

fn row(item: &Fragment, glyph: GlyphMode) -> PickRow {
	PickRow::new(item, &THEME, glyph)
}

fn ansi(row: &PickRow, active: bool, matched: &[usize], width: usize) -> String {
	Ansi::new(&THEME, GlyphMode::Ascii, true).line(&row.line(active, matched, width))
}

#[test]
fn text_is_the_row_without_color() {
	let clean = row(&resource::label(label!("clean")), GlyphMode::Ascii);
	assert_eq!(clean.text(), "clean");
	let nerd = row(&git::commit("abc1234"), GlyphMode::Nerd);
	assert_eq!(nerd.text(), "\u{f417} abc1234");
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Nerd, false).line(&nerd.line(true, &[], WIDE)),
		"\u{f054} \u{f417} abc1234"
	);
}

#[test]
fn active_row_has_the_pointer_other_is_pending() {
	let clean = row(&resource::label(label!("clean")), GlyphMode::Ascii);
	assert_eq!(
		ansi(&clean, true, &[], WIDE),
		"\x1b[36m\x1b[1m>\x1b[0m \x1b[35m\x1b[1mclean\x1b[0m"
	);
	assert_eq!(
		ansi(&clean, false, &[], WIDE),
		"  \x1b[35m\x1b[2m\x1b[3mclean\x1b[0m"
	);
}

#[test]
fn matched_char_in_a_colored_token_keeps_its_hue_and_gains_bold() {
	let tmp = row(&path::file(Path::new("/tmp")), GlyphMode::Ascii);
	assert_eq!(
		ansi(&tmp, true, &[1], WIDE),
		"\x1b[36m\x1b[1m>\x1b[0m \x1b[36m/\x1b[0m\x1b[36m\x1b[1mt\x1b[0m\x1b[36mmp\x1b[0m"
	);
	let size = row(&resource::size(1536), GlyphMode::Ascii);
	assert_eq!(size.text(), "1.5KiB");
	assert_eq!(
		ansi(&size, true, &[3], WIDE),
		"\x1b[36m\x1b[1m>\x1b[0m 1.5\x1b[1m\x1b[2mK\x1b[0m\x1b[2miB\x1b[0m"
	);
	assert_eq!(
		ansi(&size, true, &[0], WIDE),
		"\x1b[36m\x1b[1m>\x1b[0m \x1b[1m1\x1b[0m.5\x1b[2mKiB\x1b[0m"
	);
}

#[test]
fn matched_char_on_a_pending_row_keeps_hue_dim_italic() {
	let clean = row(&resource::label(label!("clean")), GlyphMode::Ascii);
	assert_eq!(
		ansi(&clean, false, &[1], WIDE),
		"  \x1b[35m\x1b[2m\x1b[3mc\x1b[0m\x1b[35m\x1b[1m\x1b[2m\x1b[3ml\x1b[0m\x1b[35m\x1b[2m\x1b[3mean\x1b[0m"
	);
}

#[test]
fn color_off_has_no_highlight_byte() {
	let clean = row(&resource::label(label!("clean")), GlyphMode::Ascii);
	let line = clean.line(true, &[0, 1], WIDE);
	assert_eq!(plain_line(&line), "> clean");
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Ascii, false).line(&line),
		"> clean"
	);
	assert_eq!(markup_line(&line), "{pick.pointer}>{/} {label}clean{/}");
}

#[test]
fn row_is_cut_to_the_width_and_late_match_is_ignored() {
	let clean = row(&resource::label(label!("clean")), GlyphMode::Ascii);
	assert_eq!(plain_line(&clean.line(true, &[4], 3)), "> cle");
	assert_eq!(
		ansi(&clean, true, &[4, 9], 3),
		"\x1b[36m\x1b[1m>\x1b[0m \x1b[35m\x1b[1mcle\x1b[0m"
	);
	assert_eq!(plain_line(&clean.line(true, &[], 0)), "> ");
}

#[test]
fn tab_takes_each_cell_up_to_its_stop() {
	let before_tab = "OK   2026-10-26T11:31:28+01:00_doctor_4242";
	let tabbed = row(
		&Fragment::from(DemoLeaf::new(
			"OK   2026-10-26T11:31:28+01:00_doctor_4242\tmain",
		)),
		GlyphMode::Ascii,
	);
	assert!(tabbed.text().starts_with(&format!("{before_tab}\t")));
	assert_eq!(
		plain_line(&tabbed.line(true, &[], 46)),
		format!("> {before_tab}\t")
	);
	assert_eq!(
		plain_line(&tabbed.line(true, &[], 45)),
		format!("> {before_tab}")
	);
}
