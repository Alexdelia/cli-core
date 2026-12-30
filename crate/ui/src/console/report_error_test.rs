use std::io;
use std::path::PathBuf;
use std::sync::Arc;

use clap::ColorChoice;

use super::{
	LiveChoice, Mode, OutputOption, Stdio, StreamColor, Terminal, UiEnv, mode, report_error,
};
use crate::event::{Notice, TerminalSize};
use crate::event_log::LogError;
use crate::glyph::GlyphMode;
use crate::run_dir::CreateError;
use crate::test_support::captured_on::captured_on;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::{THEME, prose};

const BOTH_TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: Some(TerminalSize { cols: 80, rows: 24 }),
	stderr_is_terminal: true,
};

const LOG_HELPED: &str =
	"error: no run of zzzz outside any worktree\nhelp: --any-worktree searches every worktree\n";

const NERD_TTY: Mode = Mode {
	glyph: GlyphMode::Nerd,
	..TTY
};

fn reported_notice(mode: Mode, notice: &Notice) -> (String, String) {
	let mut captured = captured_on(Terminal::default());
	report_error(&mut captured.stdio, mode, notice).unwrap();
	(captured.out.text().unwrap(), captured.err.text().unwrap())
}

fn helped() -> Notice {
	Notice {
		help: Some(prose!("--any-worktree searches every worktree")),
		prose: prose!("no run of zzzz outside any worktree"),
	}
}

fn nerd(option: OutputOption) -> OutputOption {
	OutputOption {
		glyph: Some(GlyphMode::Nerd),
		..option
	}
}

fn helped_stderr(option: OutputOption, terminal: Terminal, env: &UiEnv) -> String {
	reported_notice(mode(&nerd(option), &terminal, env, &THEME), &helped()).1
}

#[test]
fn help_follows_on_its_own_line() {
	assert_eq!(reported_notice(PLAIN, &helped()).1, LOG_HELPED);
	assert_eq!(
		helped_stderr(OutputOption::default(), BOTH_TERMINAL, &UiEnv::default()),
		"\x1b[31m\x1b[1m\u{f057} error\x1b[0m: no run of zzzz outside any worktree\n  \x1b[36m\x1b[1mhelp\x1b[0m: --any-worktree searches every worktree\n"
	);
}

#[test]
fn redirected_stderr_under_a_live_stdout_gets_the_log_shape() {
	let stdout_only = Terminal {
		stderr_is_terminal: false,
		..BOTH_TERMINAL
	};
	let decided = mode(
		&nerd(OutputOption::default()),
		&stdout_only,
		&UiEnv::default(),
		&THEME,
	);
	assert!(decided.live);
	assert_eq!(
		reported_notice(decided, &helped()),
		(String::new(), LOG_HELPED.to_owned())
	);
}

#[test]
fn plain_environment_on_a_terminal_stderr_gets_the_log_shape() {
	let claude_code = UiEnv {
		claude_code: true,
		..UiEnv::default()
	};
	let dumb = UiEnv {
		term: Some("dumb".to_owned()),
		..UiEnv::default()
	};
	for env in [claude_code, dumb] {
		assert_eq!(
			helped_stderr(OutputOption::default(), BOTH_TERMINAL, &env),
			LOG_HELPED,
			"{env:?}"
		);
	}
}

#[test]
fn live_never_on_a_terminal_stderr_gets_the_log_shape_without_glyph() {
	let never = OutputOption {
		live: Some(LiveChoice::Never),
		..OutputOption::default()
	};
	assert_eq!(
		helped_stderr(never, BOTH_TERMINAL, &UiEnv::default()),
		"\x1b[31m\x1b[1merror\x1b[0m: no run of zzzz outside any worktree\n\x1b[36m\x1b[1mhelp\x1b[0m: --any-worktree searches every worktree\n"
	);
}

#[test]
fn forced_color_into_a_redirected_stderr_has_no_glyph() {
	let stdout_only = Terminal {
		stderr_is_terminal: false,
		..BOTH_TERMINAL
	};
	let always = OutputOption {
		color: Some(ColorChoice::Always),
		..OutputOption::default()
	};
	assert_eq!(
		helped_stderr(always, stdout_only, &UiEnv::default()),
		"\x1b[31m\x1b[1merror\x1b[0m: no run of zzzz outside any worktree\n\x1b[36m\x1b[1mhelp\x1b[0m: --any-worktree searches every worktree\n"
	);
}

#[test]
fn markup_on_a_terminal_stderr_keeps_the_log_shape() {
	let markup = OutputOption {
		markup: true,
		..OutputOption::default()
	};
	assert_eq!(
		helped_stderr(markup, BOTH_TERMINAL, &UiEnv::default()),
		"{keyword}error{/}: no run of zzzz outside any worktree\n{keyword}help{/}: --any-worktree searches every worktree\n"
	);
}

fn create() -> LogError {
	LogError::from(CreateError {
		dir: PathBuf::from("/tmp/x"),
		source: io::Error::from(io::ErrorKind::PermissionDenied),
	})
}

fn reported(mode: Mode, error: &LogError) -> (String, String) {
	reported_notice(mode, &Notice::from(error.prose()))
}

#[test]
fn create_error_line_names_the_dir() {
	assert_eq!(
		reported(MARKUP, &create()),
		(
			String::new(),
			"{keyword}error{/}: cannot create run log in {path.file}/tmp/x{/}: {io_error}permission denied{/}\n".to_owned()
		)
	);
	assert_eq!(
		reported(PLAIN, &create()).1,
		"error: cannot create run log in /tmp/x: permission denied\n"
	);
	assert_eq!(
		reported(NERD_TTY, &create()).1,
		"\x1b[31m\x1b[1m\u{f057} error\x1b[0m: cannot create run log in \x1b[36m/tmp/x\x1b[0m: \x1b[31m\x1b[3mpermission denied\x1b[0m\n"
	);
}

#[test]
fn live_mode_without_stderr_color_is_plain() {
	let live_uncolored = Mode {
		color: StreamColor::default(),
		glyph: GlyphMode::Ascii,
		..NERD_TTY
	};
	assert_eq!(
		reported(live_uncolored, &create()).1,
		"error: cannot create run log in /tmp/x: permission denied\n"
	);
}

#[test]
fn append_mode_with_stderr_color_is_colored_in_ascii() {
	let colored_stderr = Mode {
		color: StreamColor {
			stderr: true,
			stdout: false,
		},
		..PLAIN
	};
	let stderr = reported(colored_stderr, &create()).1;
	assert!(
		stderr.starts_with("\x1b[31m\x1b[1merror\x1b[0m:"),
		"{stderr}"
	);
}

#[test]
fn append_and_sink_error_line_carry_the_io_error() {
	let append = LogError::Append(Arc::new(io::ErrorKind::StorageFull.into()));
	let sink = LogError::sink(io::Error::from(io::ErrorKind::BrokenPipe));
	assert_eq!(
		reported(MARKUP, &append).1,
		"{keyword}error{/}: cannot append to the event log: {io_error}no storage space{/}\n"
	);
	assert_eq!(
		reported(MARKUP, &sink).1,
		"{keyword}error{/}: cannot write output: {io_error}broken pipe{/}\n"
	);
}

#[test]
fn failed_report_is_returned() {
	let mut stdio = Stdio::new(
		Box::new(io::sink()),
		Box::new(FailingWriter::after(0)),
		Terminal::default(),
	);
	assert!(report_error(&mut stdio, PLAIN, &Notice::from(create().prose())).is_err());
}
