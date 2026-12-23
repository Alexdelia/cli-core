use std::env::{current_dir, var_os};
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use rustix::process::getuid;
use ui::test_support::preset_mode::{PLAIN, TTY};
use ui::{ColorEnv, GlyphMode, Mode, OutputOption, Terminal, TerminalSize, UiEnv, mode};

use super::Environment;
use crate::test_support::demo_app::DEMO;
use crate::test_support::variable_lookup::variable_lookup;

fn environment(variable_list: &[(&str, &str)]) -> Environment {
	Environment::from_lookup(
		DEMO,
		&variable_lookup(variable_list),
		1000,
		Ok(PathBuf::from("/home")),
	)
}

#[test]
fn empty_process_env_has_no_value() {
	let env = environment(&[]);
	assert_eq!(env.app, DEMO);
	assert_eq!(env.path, OsString::new());
	assert_eq!(env.tmpdir, None);
	assert_eq!(env.home, None);
	assert_eq!(env.uid, 1000);
	assert_eq!(env.cwd.unwrap(), Path::new("/home"));
	assert_eq!(env.ui, UiEnv::default());
	assert!(env.log_filter.warning().is_none());
}

#[test]
fn process_env_feeds_each_field() {
	let env = environment(&[
		("PATH", "/bin"),
		("TMPDIR", "/run/user/1000"),
		("HOME", "/home/a"),
		("DEMO_GLYPHS", "nerd"),
		("TERM", "linux"),
		("CLAUDECODE", "1"),
		("NO_COLOR", "1"),
		("DEMO_LOG", "a=b=c"),
	]);
	assert_eq!(env.path, OsString::from("/bin"));
	assert!(env.log_filter.warning().is_some());
	assert_eq!(env.tmpdir.as_deref(), Some(Path::new("/run/user/1000")));
	assert_eq!(env.home.as_deref(), Some(Path::new("/home/a")));
	assert_eq!(
		env.ui,
		UiEnv {
			glyph: Some("nerd".to_owned()),
			term: Some("linux".to_owned()),
			claude_code: true,
			color: ColorEnv {
				no_color: true,
				..ColorEnv::default()
			},
		}
	);
}

#[test]
fn glyph_variable_uses_the_app_prefix() {
	assert_eq!(
		environment(&[("DEMO_GLYPHS", "nerd")]).ui.glyph.as_deref(),
		Some("nerd")
	);
	assert_eq!(environment(&[("OTHER_GLYPHS", "nerd")]).ui.glyph, None);
}

#[test]
fn log_variable_uses_the_app_prefix() {
	assert!(
		environment(&[("DEMO_LOG", "alpha=loud")])
			.log_filter
			.warning()
			.is_some()
	);
	assert!(
		environment(&[("OTHER_LOG", "alpha=loud")])
			.log_filter
			.warning()
			.is_none()
	);
}

#[test]
fn empty_home_counts_as_unset() {
	assert_eq!(environment(&[("HOME", "")]).home, None);
}

#[test]
fn config_home_comes_from_xdg_config_home() {
	assert_eq!(
		environment(&[("XDG_CONFIG_HOME", "/home/a/.config")])
			.config_home
			.as_deref(),
		Some(Path::new("/home/a/.config"))
	);
}

#[test]
fn empty_xdg_config_home_is_unset() {
	assert_eq!(environment(&[("XDG_CONFIG_HOME", "")]).config_home, None);
}

#[test]
fn empty_no_color_does_not_count() {
	assert!(!environment(&[("NO_COLOR", "")]).ui.color.no_color);
}

#[test]
fn clicolor_zero_sets_clicolor_off() {
	assert!(environment(&[("CLICOLOR", "0")]).ui.color.clicolor_off);
	assert!(!environment(&[("CLICOLOR", "1")]).ui.color.clicolor_off);
	assert!(!environment(&[]).ui.color.clicolor_off);
}

#[test]
fn clicolor_force_needs_a_value() {
	assert!(
		!environment(&[("CLICOLOR_FORCE", "")])
			.ui
			.color
			.clicolor_force
	);
	assert!(
		environment(&[("CLICOLOR_FORCE", "1")])
			.ui
			.color
			.clicolor_force
	);
}

#[test]
fn clicolor_force_zero_does_not_force() {
	assert!(
		!environment(&[("CLICOLOR_FORCE", "0")])
			.ui
			.color
			.clicolor_force
	);
}

#[test]
fn claude_code_env_forces_plain_on_a_terminal() {
	let terminal = Terminal {
		is_terminal: true,
		stderr_is_terminal: true,
		size: Some(TerminalSize { rows: 24, cols: 80 }),
	};
	let option = OutputOption::default();
	assert_eq!(
		mode(&option, &terminal, &environment(&[]).ui, &ui::THEME),
		Mode {
			glyph: GlyphMode::Ascii,
			..TTY
		}
	);
	assert_eq!(
		mode(
			&option,
			&terminal,
			&environment(&[("CLAUDECODE", "1")]).ui,
			&ui::THEME
		),
		PLAIN
	);
}

#[test]
fn process_environment_reads_the_current_dir() {
	assert_eq!(
		Environment::from_process(DEMO).cwd.unwrap(),
		current_dir().unwrap()
	);
}

#[test]
fn process_environment_reads_the_path_and_the_user() {
	let env = Environment::from_process(DEMO);
	assert_eq!(env.app, DEMO);
	assert_eq!(env.path, var_os("PATH").unwrap_or_default());
	assert_eq!(env.uid, getuid().as_raw());
}

#[test]
fn log_root_sits_under_tmpdir_per_app_and_user() {
	let env = environment(&[("TMPDIR", "/run/user/1000")]);
	assert_eq!(env.log_root(), Path::new("/run/user/1000/demo-1000/log"));
}

#[test]
fn log_root_without_tmpdir_falls_back_to_tmp() {
	assert_eq!(environment(&[]).log_root(), Path::new("/tmp/demo-1000/log"));
}

#[test]
fn log_root_outlives_the_nix_shell() {
	let env = environment(&[
		("IN_NIX_SHELL", "impure"),
		("NIX_BUILD_TOP", "/tmp/nix-shell.a1B2c3"),
		("TMPDIR", "/tmp/nix-shell.a1B2c3"),
	]);
	assert_eq!(env.log_root(), Path::new("/tmp/demo-1000/log"));
}

#[test]
fn any_agent_variable_forces_the_agent_output() {
	assert!(environment(&[("CURSOR_AGENT", "1")]).ui.claude_code);
}
