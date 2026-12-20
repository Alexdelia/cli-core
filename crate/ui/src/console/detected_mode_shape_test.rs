use super::{LiveChoice, OutputOption, StreamColor, Terminal, UiEnv, mode};
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::test_support::ui_env::{
	PIPE, SIZELESS_TERMINAL, TERMINAL, claude_code, color, live, plain_env, term,
};
use crate::{THEME, Theme};

#[test]
fn stderr_shape_follows_the_live_rule_on_stderr() {
	let stderr_only = Terminal {
		is_terminal: false,
		..TERMINAL
	};
	let stdout_only = Terminal {
		stderr_is_terminal: false,
		..TERMINAL
	};
	let case_list = [
		(color(None), TERMINAL, plain_env(), LineShape::Terminal),
		(
			color(None),
			SIZELESS_TERMINAL,
			plain_env(),
			LineShape::Terminal,
		),
		(color(None), stderr_only, plain_env(), LineShape::Terminal),
		(color(None), stdout_only, plain_env(), LineShape::Log),
		(color(None), TERMINAL, claude_code(), LineShape::Log),
		(color(None), TERMINAL, term("dumb"), LineShape::Log),
		(
			live(LiveChoice::Never),
			TERMINAL,
			plain_env(),
			LineShape::Log,
		),
		(
			live(LiveChoice::Always),
			PIPE,
			plain_env(),
			LineShape::Terminal,
		),
	];
	for (option, terminal, env, expected) in case_list {
		assert_eq!(
			mode(&option, &terminal, &env, &THEME).stderr_shape,
			expected,
			"{option:?} {terminal:?} {env:?}"
		);
	}
	let markup = OutputOption {
		markup: true,
		..OutputOption::default()
	};
	assert_eq!(
		mode(&markup, &TERMINAL, &plain_env(), &THEME).stderr_shape,
		LineShape::Log
	);
}

#[test]
fn markup_on_a_terminal_has_no_color() {
	let option = OutputOption {
		markup: true,
		..OutputOption::default()
	};
	let mode = mode(&option, &TERMINAL, &plain_env(), &THEME);
	assert_eq!(mode.color, StreamColor::default());
}

#[test]
fn markup_is_never_live() {
	let option = OutputOption {
		live: Some(LiveChoice::Always),
		markup: true,
		..OutputOption::default()
	};
	let mode = mode(&option, &TERMINAL, &plain_env(), &THEME);
	assert!(mode.markup && !mode.live);
}

#[test]
fn glyph_follows_detection() {
	let nerd_env = UiEnv {
		glyph: Some("nerd".to_owned()),
		term: Some("xterm-256color".to_owned()),
		..UiEnv::default()
	};
	let linux_console = UiEnv {
		term: Some("linux".to_owned()),
		..nerd_env.clone()
	};
	let ascii_override = OutputOption {
		glyph: Some(GlyphMode::Ascii),
		..OutputOption::default()
	};
	let default = OutputOption::default();
	assert_eq!(
		mode(&default, &TERMINAL, &nerd_env, &THEME).glyph,
		GlyphMode::Nerd
	);
	assert_eq!(
		mode(&default, &TERMINAL, &linux_console, &THEME).glyph,
		GlyphMode::Ascii
	);
	assert_eq!(
		mode(&ascii_override, &TERMINAL, &nerd_env, &THEME).glyph,
		GlyphMode::Ascii
	);
}

#[test]
fn mode_carries_the_theme_it_was_given() {
	static APP: Theme = crate::theme![THEME];
	let decided = mode(&color(None), &PIPE, &plain_env(), &APP);
	assert_eq!(decided.theme, &APP);
}
