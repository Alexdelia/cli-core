use clap::ColorChoice;

use super::{ColorEnv, LiveChoice, OutputOption, StreamColor, Terminal, UiEnv, mode};
use crate::event::TerminalSize;
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::{THEME, Theme};

const TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: Some(TerminalSize { cols: 80, rows: 24 }),
	stderr_is_terminal: true,
};
const SIZELESS_TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: None,
	stderr_is_terminal: true,
};
const PIPE: Terminal = Terminal {
	is_terminal: false,
	size: None,
	stderr_is_terminal: false,
};

fn color(choice: Option<ColorChoice>) -> OutputOption {
	OutputOption {
		color: choice,
		..OutputOption::default()
	}
}

fn live(choice: LiveChoice) -> OutputOption {
	OutputOption {
		live: Some(choice),
		..OutputOption::default()
	}
}

fn plain_env() -> UiEnv {
	UiEnv::default()
}

fn claude_code() -> UiEnv {
	UiEnv {
		claude_code: true,
		..UiEnv::default()
	}
}

fn no_color() -> UiEnv {
	UiEnv {
		color: ColorEnv {
			no_color: true,
			..ColorEnv::default()
		},
		..UiEnv::default()
	}
}

fn term(value: &str) -> UiEnv {
	UiEnv {
		term: Some(value.to_owned()),
		..UiEnv::default()
	}
}

#[test]
fn terminal_is_live_and_colored() {
	let mode = mode(&color(None), &TERMINAL, &plain_env(), &THEME);
	assert!(mode.live);
	assert_eq!(
		mode.color,
		StreamColor {
			stderr: true,
			stdout: true
		}
	);
}

#[test]
fn pipe_is_neither_live_nor_colored() {
	let mode = mode(&color(None), &PIPE, &plain_env(), &THEME);
	assert!(!mode.live);
	assert_eq!(mode.color, StreamColor::default());
}

#[test]
fn no_color_keeps_live_view_without_color() {
	let mode = mode(&color(None), &TERMINAL, &no_color(), &THEME);
	assert!(mode.live);
	assert_eq!(mode.color, StreamColor::default());
}

#[test]
fn term_dumb_is_neither_live_nor_colored() {
	let mode = mode(&color(None), &TERMINAL, &term("dumb"), &THEME);
	assert!(!mode.live);
	assert!(!mode.color.stdout);
}

#[test]
fn clicolor_zero_disables_color_only() {
	let env = UiEnv {
		color: ColorEnv {
			clicolor_off: true,
			..ColorEnv::default()
		},
		..UiEnv::default()
	};
	let mode = mode(&color(None), &TERMINAL, &env, &THEME);
	assert!(mode.live);
	assert!(!mode.color.stdout);
}

#[test]
fn clicolor_force_colors_a_pipe() {
	let env = UiEnv {
		color: ColorEnv {
			clicolor_force: true,
			..ColorEnv::default()
		},
		..UiEnv::default()
	};
	let mode = mode(&color(None), &PIPE, &env, &THEME);
	assert!(!mode.live);
	assert!(mode.color.stdout);
}

#[test]
fn color_always_into_a_pipe_is_colored_but_not_live() {
	let mode = mode(
		&color(Some(ColorChoice::Always)),
		&PIPE,
		&plain_env(),
		&THEME,
	);
	assert!(!mode.live);
	assert!(mode.color.stdout);
}

#[test]
fn color_never_on_a_terminal_stays_live() {
	let mode = mode(
		&color(Some(ColorChoice::Never)),
		&TERMINAL,
		&plain_env(),
		&THEME,
	);
	assert!(mode.live);
	assert!(!mode.color.stdout);
}

#[test]
fn piped_stdout_with_terminal_stderr_colors_stderr_only() {
	let terminal = Terminal {
		is_terminal: false,
		size: None,
		stderr_is_terminal: true,
	};
	let mode = mode(&color(None), &terminal, &plain_env(), &THEME);
	assert_eq!(
		mode.color,
		StreamColor {
			stderr: true,
			stdout: false
		}
	);
}

#[test]
fn live_always_into_a_pipe_is_live() {
	let mode = mode(&live(LiveChoice::Always), &PIPE, &plain_env(), &THEME);
	assert!(mode.live);
	assert!(!mode.color.stdout);
}

#[test]
fn live_never_on_a_terminal_is_not_live() {
	let mode = mode(&live(LiveChoice::Never), &TERMINAL, &plain_env(), &THEME);
	assert!(!mode.live);
	assert!(mode.color.stdout);
}

#[test]
fn live_auto_follows_the_terminal() {
	assert!(mode(&live(LiveChoice::Auto), &TERMINAL, &plain_env(), &THEME).live);
	assert!(!mode(&live(LiveChoice::Auto), &PIPE, &plain_env(), &THEME).live);
}

#[test]
fn claude_code_is_neither_live_nor_colored() {
	let mode = mode(&color(None), &TERMINAL, &claude_code(), &THEME);
	assert!(!mode.live && !mode.color.stdout);
}

#[test]
fn sizeless_terminal_is_not_live() {
	assert!(!mode(&color(None), &SIZELESS_TERMINAL, &plain_env(), &THEME).live);
}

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
