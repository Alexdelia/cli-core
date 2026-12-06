use clap::ColorChoice;

use super::{UiEnv, color_enabled};

fn env<F>(adjust: F) -> UiEnv
where
	F: FnOnce(&mut UiEnv),
{
	let mut env = UiEnv::default();
	adjust(&mut env);
	env
}

#[test]
fn explicit_choice_beats_the_environment() {
	let hostile = env(|env| env.color.no_color = true);
	assert!(color_enabled(Some(ColorChoice::Always), false, &hostile));
	assert!(!color_enabled(
		Some(ColorChoice::Never),
		true,
		&UiEnv::default()
	));
}

#[test]
fn auto_follows_the_terminal() {
	assert!(color_enabled(
		Some(ColorChoice::Auto),
		true,
		&UiEnv::default()
	));
	assert!(color_enabled(None, true, &UiEnv::default()));
	assert!(!color_enabled(None, false, &UiEnv::default()));
}

#[test]
fn no_color_beats_clicolor_force() {
	let both = env(|env| {
		env.color.no_color = true;
		env.color.clicolor_force = true;
	});
	assert!(!color_enabled(None, true, &both));
}

#[test]
fn clicolor_force_beats_clicolor_zero_and_dumb() {
	let forced = env(|env| {
		env.color.clicolor_force = true;
		env.color.clicolor_off = true;
		env.term = Some("dumb".to_owned());
	});
	assert!(color_enabled(None, false, &forced));
}

#[test]
fn clicolor_zero_dumb_and_claude_code_disable_a_terminal() {
	assert!(!color_enabled(
		None,
		true,
		&env(|env| env.color.clicolor_off = true)
	));
	assert!(!color_enabled(
		None,
		true,
		&env(|env| env.term = Some("dumb".to_owned()))
	));
	assert!(!color_enabled(
		None,
		true,
		&env(|env| env.claude_code = true)
	));
}
