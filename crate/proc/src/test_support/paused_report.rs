#![cfg(feature = "report")]

use std::io::{self, Write};

use ui::test_support::preset_mode::TTY;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{Mode, ReportConfig, Stdio, StreamColor, TerminalSize};

use super::awaited_screen::AwaitedScreen;
use super::paused_input::{PausedInput, sized_terminal};
use super::paused_run::{PausedRun, TtyRun, paused_run, tty_run};
use super::run_input::stdio;
use super::scripted_interrupt::ScriptedInterrupt;
use crate::runner::Runner;
use crate::session::Session;

const COLORLESS_TTY: Mode = Mode {
	color: StreamColor {
		stderr: false,
		stdout: false,
	},
	..TTY
};
const TERMINAL: TerminalSize = TerminalSize { cols: 60, rows: 8 };

pub(crate) fn paused_report_on<T>(
	runner: &dyn Runner,
	screen: &AwaitedScreen,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		mode: COLORLESS_TTY,
		on_terminal: true,
		report: Some(ReportConfig::default()),
		stdio: Stdio::new(
			Box::new(screen.clone()),
			Box::new(io::sink()),
			sized_terminal(Some(TERMINAL)),
		),
		..PausedInput::plain(runner, &interrupt)
	};
	paused_run(input, body)
}

pub(crate) fn paused_report_through<T>(
	runner: &dyn Runner,
	out: Box<dyn Write + Send>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		report: Some(ReportConfig::default()),
		stdio: stdio(out),
		..PausedInput::plain(runner, &interrupt)
	};
	tty_run(input, &SharedBuffer::default(), body)
}

pub(crate) fn paused_report_tty<T>(
	runner: &dyn Runner,
	out: &SharedBuffer,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		mode: TTY,
		on_terminal: true,
		report: Some(ReportConfig::default()),
		stdio: Stdio::new(
			Box::new(out.clone()),
			Box::new(io::sink()),
			sized_terminal(Some(TERMINAL)),
		),
		..PausedInput::plain(runner, &interrupt)
	};
	tty_run(input, out, body)
}
