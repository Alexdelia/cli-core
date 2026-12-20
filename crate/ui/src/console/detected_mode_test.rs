use super::{ColorEnv, LiveChoice, StreamColor, Terminal, UiEnv, mode};
use crate::THEME;
use crate::test_support::ui_env::{
	PIPE, SIZELESS_TERMINAL, TERMINAL, claude_code, color, live, plain_env, term,
};
use clap::ColorChoice;

fn no_color() -> UiEnv {
	UiEnv {
		color: ColorEnv {
			no_color: true,
			..ColorEnv::default()
		},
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
