use super::git::{branch, commit, date, subject};
use crate::GlyphMode;
use crate::test_support::shown::{ansi, markup, plain};

#[test]
fn git_branch_has_no_mark_in_nerd_mode() {
	assert_eq!(plain(branch("demo-123")), "demo-123");
	assert_eq!(markup(branch("demo-123")), "{git.branch}demo-123{/}");
	assert_eq!(
		ansi(GlyphMode::Ascii, branch("demo-123")),
		"\u{1b}[38;2;232;78;49m\u{1b}[1mdemo-123\u{1b}[0m"
	);
	assert_eq!(
		ansi(GlyphMode::Nerd, branch("demo-123")),
		"\u{1b}[38;2;232;78;49m\u{1b}[1mdemo-123\u{1b}[0m"
	);
}

#[test]
fn git_commit_renders() {
	assert_eq!(plain(commit("a1b2c3d")), "a1b2c3d");
	assert_eq!(markup(commit("a1b2c3d")), "{git.commit}a1b2c3d{/}");
	assert_eq!(
		ansi(GlyphMode::Ascii, commit("a1b2c3d")),
		"\u{1b}[38;2;232;78;49m\u{1b}[1ma1b2c3d\u{1b}[0m"
	);
	assert_eq!(
		ansi(GlyphMode::Nerd, commit("a1b2c3d")),
		"\u{1b}[38;2;232;78;49m\u{1b}[1m\u{f417} a1b2c3d\u{1b}[0m"
	);
}

#[test]
fn git_commit_hides_control_character() {
	assert_eq!(plain(commit("a\u{1b}b")), "a\\eb");
}

#[test]
fn git_branch_hides_control_character() {
	assert_eq!(plain(branch("a\nb")), "a\\nb");
}

#[test]
fn git_subject_and_date_are_neutral_text() {
	for (fragment, text, tag) in [
		(subject("fix the env"), "fix the env", "git.subject"),
		(
			date("2026-11-17T10:00:00+01:00"),
			"2026-11-17T10:00:00+01:00",
			"git.date",
		),
	] {
		assert_eq!(plain(fragment.clone()), text);
		assert_eq!(ansi(GlyphMode::Nerd, fragment.clone()), text);
		assert_eq!(markup(fragment), format!("{{{tag}}}{text}{{/}}"));
	}
}

#[test]
fn git_subject_hides_control_character() {
	assert_eq!(plain(subject("a\u{1b}[31mb")), "a\\e[31mb");
}
