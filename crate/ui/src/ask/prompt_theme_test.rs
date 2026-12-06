use dialoguer::theme::Theme as _;
use fuzzy_matcher::skim::SkimMatcherV2;

use super::prompt_theme::PromptTheme;
use super::query_line::query_line;
use crate::console::Mode;
use crate::glyph::GlyphMode;
use crate::layout;
use crate::resource;
use crate::resource::tool::git;
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::{Ansi, Fragment, Serializer as _, THEME, label};

const COL_COUNT: usize = 80;

fn question() -> Vec<Fragment> {
	vec![resource::label(label!("clean")), resource::size(1536)]
}

fn item_list() -> Vec<Fragment> {
	["DM-1", "develop"].map(git::branch).to_vec()
}

fn prompt(mode: Mode) -> String {
	let mut out = String::new();
	PromptTheme::confirming(mode, question(), None)
		.format_confirm_prompt(&mut out, "ignored", Some(false))
		.unwrap();
	out
}

fn prompt_in(mode: Mode, col_count: usize) -> String {
	let mut out = String::new();
	PromptTheme::confirming(mode, question(), Some(col_count))
		.format_confirm_prompt(&mut out, "ignored", Some(false))
		.unwrap();
	out
}

fn selection(mode: Mode, selection: Option<bool>) -> String {
	let mut out = String::new();
	PromptTheme::confirming(mode, question(), None)
		.format_confirm_prompt_selection(&mut out, "ignored", selection)
		.unwrap();
	out
}

fn query(mode: Mode, search_term: &str, caret_byte: usize) -> String {
	let mut out = String::new();
	PromptTheme::picking(mode, &item_list(), COL_COUNT)
		.format_fuzzy_select_prompt(&mut out, "ignored", search_term, caret_byte)
		.unwrap();
	out
}

fn item(mode: Mode, key: &str, active: bool, highlight: bool, search_term: &str) -> String {
	let mut out = String::new();
	PromptTheme::picking(mode, &item_list(), COL_COUNT)
		.format_fuzzy_select_prompt_item(
			&mut out,
			key,
			active,
			highlight,
			&SkimMatcherV2::default(),
			search_term,
		)
		.unwrap();
	out
}

#[test]
fn prompt_theme_follows_the_mode_color() {
	let plain = prompt(PLAIN);
	assert_eq!(plain, "clean 1.5KiB [y/N] ");
	assert!(!plain.contains('\x1b'), "{plain:?}");
	let selected = selection(PLAIN, Some(true));
	assert!(!selected.contains('\x1b'), "{selected:?}");
	let ansi = Ansi::new(&THEME, GlyphMode::Ascii, true);
	assert_eq!(prompt(TTY), ansi.line(&layout::confirm_prompt(&question())));
	assert_eq!(
		prompt(TTY),
		"\x1b[35m\x1b[1mclean\x1b[0m 1.5\x1b[2mKiB\x1b[0m [\x1b[32m\x1b[1my\x1b[0m/\x1b[31m\x1b[1mN\x1b[0m] "
	);
	for plain_pick in [
		query(PLAIN, "dv", 1),
		item(PLAIN, "develop", true, true, "dv"),
		item(PLAIN, "DM-1", false, true, "m"),
	] {
		assert!(!plain_pick.contains('\x1b'), "{plain_pick:?}");
	}
	assert_eq!(query(TTY, "dv", 1), ansi.line(&query_line("dv", 1, true)));
	assert_eq!(
		item(TTY, "develop", true, true, "dv"),
		"\x1b[36m\x1b[1m>\x1b[0m \x1b[38;2;232;78;49m\x1b[1mdevelop\x1b[0m"
	);
}

#[test]
fn confirm_prompt_keeps_its_choice_on_a_narrow_terminal() {
	assert_eq!(prompt_in(PLAIN, 3), "clean 1.5KiB [y/N] ");
	assert_eq!(prompt_in(MARKUP, 3), prompt(MARKUP));
	assert_eq!(prompt_in(TTY, 19), prompt(TTY));
	let narrow = prompt_in(TTY, 18);
	assert_eq!(console::strip_ansi_codes(&narrow), "clean 1.... [y/N] ");
	assert!(narrow.contains("\x1b[2m...\x1b[0m"), "{narrow:?}");
}

#[test]
fn markup_prompt_names_its_leaf() {
	assert_eq!(
		prompt(MARKUP),
		"{label}clean{/} {size}1.5KiB{/} {prompt}[y/N]{/} "
	);
	assert_eq!(query(MARKUP, "dv", 2), "dv{prompt}|{/}");
	assert_eq!(
		item(MARKUP, "develop", true, true, "dv"),
		"{pick.pointer}>{/} {git.branch}develop{/}"
	);
}

#[test]
fn selection_is_the_question_then_the_answer() {
	assert_eq!(selection(PLAIN, Some(true)), "clean 1.5KiB yes");
	assert_eq!(selection(PLAIN, Some(false)), "clean 1.5KiB no");
	assert_eq!(selection(PLAIN, None), "clean 1.5KiB no");
}

#[test]
fn query_shows_the_caret_and_no_label() {
	assert_eq!(query(PLAIN, "dv", 1), "d|v");
	assert_eq!(query(TTY, "dv", 2), "dv\x1b[7m \x1b[0m");
}

#[test]
fn pick_item_is_the_row_of_its_key() {
	assert_eq!(item(PLAIN, "develop", true, true, ""), "> develop");
	assert_eq!(item(PLAIN, "DM-1", false, true, ""), "  DM-1");
	assert_eq!(item(PLAIN, "unknown", true, true, ""), "");
}

#[test]
fn matched_char_gains_bold_only_when_highlighting() {
	let pending = "\x1b[38;2;232;78;49m\x1b[2m\x1b[3m";
	let pending_bold = "\x1b[38;2;232;78;49m\x1b[1m\x1b[2m\x1b[3m";
	assert_eq!(
		item(TTY, "DM-1", false, true, "m"),
		format!("  {pending}D\x1b[0m{pending_bold}M\x1b[0m{pending}-1\x1b[0m")
	);
	assert_eq!(
		item(TTY, "DM-1", false, false, "m"),
		format!("  {pending}DM-1\x1b[0m")
	);
	assert_eq!(
		item(TTY, "DM-1", false, true, "zz"),
		format!("  {pending}DM-1\x1b[0m")
	);
}

#[test]
fn pick_never_reports_a_selection() {
	let mut out = String::new();
	PromptTheme::picking(TTY, &item_list(), COL_COUNT)
		.format_input_prompt_selection(&mut out, "ignored", "develop")
		.unwrap();
	assert_eq!(out, "");
	let theme = PromptTheme::picking(TTY, &item_list(), COL_COUNT);
	assert_eq!(theme.key_list(), ["DM-1", "develop"]);
}
