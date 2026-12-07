use std::io;
use std::os::fd::OwnedFd;

use ui::test_support::preset_mode::TTY;
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{Stdio, TerminalSize};

use super::paused_input::{PausedInput, sized_terminal};
use super::paused_run::{TtyRun, tty_run};
use super::scripted_interrupt::ScriptedInterrupt;
use crate::runner::Runner;
use crate::session::{Session, TerminalInput};
use crate::signal_source::SignalSource;

struct Keyboard {
	foreground: Box<dyn Fn() -> bool>,
	input: OwnedFd,
	on_terminal: bool,
	prompter: Option<ScriptedPrompter>,
}

impl Keyboard {
	fn in_foreground(input: OwnedFd) -> Self {
		Self {
			input,
			on_terminal: true,
			foreground: Box::new(|| true),
			prompter: None,
		}
	}
}

pub(crate) fn paused_interactive_session<T>(
	runner: &dyn Runner,
	input: OwnedFd,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	paused_keyboard_session(runner, input, true, body)
}

pub(crate) fn paused_keyboard_session<T>(
	runner: &dyn Runner,
	input: OwnedFd,
	on_terminal: bool,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let setup = Keyboard {
		on_terminal,
		..Keyboard::in_foreground(input)
	};
	keyboard_run(runner, setup, body)
}

pub(crate) fn paused_prompted_keyboard_session<T>(
	runner: &dyn Runner,
	input: OwnedFd,
	answer_list: Vec<ScriptedAnswer>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let setup = Keyboard {
		prompter: Some(ScriptedPrompter::new(answer_list)),
		..Keyboard::in_foreground(input)
	};
	keyboard_run(runner, setup, body)
}

pub(crate) fn paused_prompted_foreground_session<T>(
	runner: &dyn Runner,
	input: OwnedFd,
	foreground: Box<dyn Fn() -> bool>,
	prompter: ScriptedPrompter,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let setup = Keyboard {
		foreground,
		prompter: Some(prompter),
		..Keyboard::in_foreground(input)
	};
	keyboard_run(runner, setup, body)
}

pub(crate) fn paused_foreground_session<T>(
	runner: &dyn Runner,
	input: OwnedFd,
	foreground: Box<dyn Fn() -> bool>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let setup = Keyboard {
		foreground,
		..Keyboard::in_foreground(input)
	};
	keyboard_run(runner, setup, body)
}

fn keyboard_run<T>(
	runner: &dyn Runner,
	keyboard: Keyboard,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let (input, out) = keyboard_input(runner, &interrupt, keyboard);
	tty_run(input, &out, body)
}

fn keyboard_input<'input>(
	runner: &'input dyn Runner,
	signal_source: &'input dyn SignalSource,
	keyboard: Keyboard,
) -> (PausedInput<'input>, SharedBuffer) {
	let size = TerminalSize { rows: 24, cols: 80 };
	let out = SharedBuffer::default();
	let plain = Stdio::new(
		Box::new(out.clone()),
		Box::new(io::sink()),
		sized_terminal(Some(size)),
	);
	let stdio = match keyboard.prompter {
		Some(prompter) => plain.with_prompter(Box::new(prompter)),
		None => plain,
	};
	let input = PausedInput {
		stdio,
		mode: TTY,
		on_terminal: keyboard.on_terminal,
		size: Some(size),
		terminal_input: TerminalInput::interactive(
			keyboard.input,
			true,
			false,
			keyboard.foreground,
		),
		..PausedInput::plain(runner, signal_source)
	};
	(input, out)
}
