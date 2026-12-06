use super::debug;
use crate::glyph::GlyphMode;
use crate::level::Level;
use crate::test_support::shown::{ansi_line, markup_line, plain_line};

#[test]
fn debug_level_is_left_out() {
	assert_eq!(
		plain_line(&debug(Level::Debug, "once::validity", "cache hit")),
		"debug: once::validity: cache hit"
	);
}

#[test]
fn other_level_follows_the_keyword() {
	assert_eq!(
		plain_line(&debug(
			Level::Warn,
			"proc::session::run_task",
			"cannot read stdout"
		)),
		"debug: warn proc::session::run_task: cannot read stdout"
	);
}

#[test]
fn keyword_and_target_are_dim_message_is_default() {
	assert_eq!(
		ansi_line(GlyphMode::Nerd, &debug(Level::Debug, "once", "hit")),
		"\x1b[2mdebug\x1b[0m: \x1b[2monce\x1b[0m: hit"
	);
}

#[test]
fn markup_tags_every_token() {
	assert_eq!(
		markup_line(&debug(Level::Error, "proc", "boom")),
		"{keyword}debug{/}: {level}error{/} {debug.target}proc{/}: {debug.message}boom{/}"
	);
}
