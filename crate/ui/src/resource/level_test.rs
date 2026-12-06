use crate::resource::debug::level;
use crate::resource::level::{ERROR, QUIET, WARN};
use crate::test_support::shown::{ansi, plain};
use crate::{GlyphMode, Leaf as _, Level, Span};

#[test]
fn level_is_its_lowercase_word() {
	let word_list: Vec<String> = [
		Level::Trace,
		Level::Debug,
		Level::Info,
		Level::Warn,
		Level::Error,
	]
	.into_iter()
	.map(|each| plain(level(each)))
	.collect();
	assert_eq!(word_list, ["trace", "debug", "info", "warn", "error"]);
}

#[test]
fn level_color_carries_its_meaning() {
	let colored = |each| ansi(GlyphMode::Ascii, level(each));
	assert_eq!(colored(Level::Warn), "\x1b[33mwarn\x1b[0m");
	assert_eq!(colored(Level::Error), "\x1b[31merror\x1b[0m");
	assert_eq!(colored(Level::Info), "\x1b[2minfo\x1b[0m");
	assert_eq!(colored(Level::Trace), "\x1b[2mtrace\x1b[0m");
}

#[test]
fn level_style_key_is_in_the_level_module() {
	assert_eq!(Level::Debug.span_list(), [Span::text(QUIET, "debug")]);
	assert_eq!(Level::Warn.span_list(), [Span::text(WARN, "warn")]);
	assert_eq!(Level::Error.span_list(), [Span::text(ERROR, "error")]);
}
