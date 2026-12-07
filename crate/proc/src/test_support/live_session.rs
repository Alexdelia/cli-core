use ui::TerminalSize;
use ui::test_support::captured_polling::captured_polling;
use ui::test_support::preset_mode::TTY;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::test_support::size_handle::SizeHandle;

use super::paused_input::{PausedInput, sized_terminal};
use super::paused_run::{TtyRun, tty_run};
use super::scripted_interrupt::ScriptedInterrupt;
use crate::journal::QUEUE_BYTE_LIMIT;
use crate::runner::Runner;
use crate::session::Session;
use crate::signal_source::SignalSource;

pub(crate) fn paused_live_session<T>(
	runner: &dyn Runner,
	size: SizeHandle,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	paused_live_session_within(runner, size, QUEUE_BYTE_LIMIT, body)
}

pub(crate) fn paused_live_session_within<T>(
	runner: &dyn Runner,
	size: SizeHandle,
	limit: usize,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let snapshot = size.get();
	live_run(runner, snapshot, size, limit, body)
}

pub(crate) fn paused_live_session_from_snapshot<T>(
	runner: &dyn Runner,
	snapshot: TerminalSize,
	size: SizeHandle,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	live_run(runner, Some(snapshot), size, QUEUE_BYTE_LIMIT, body)
}

pub(crate) fn paused_live_session_resizing<T>(
	runner: &dyn Runner,
	size: SizeHandle,
	signal_source: &dyn SignalSource,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let snapshot = size.get();
	let (input, out) = live_input(runner, signal_source, snapshot, size, QUEUE_BYTE_LIMIT);
	tty_run(input, &out, body)
}

fn live_run<T>(
	runner: &dyn Runner,
	snapshot: Option<TerminalSize>,
	size: SizeHandle,
	limit: usize,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let (input, out) = live_input(runner, &interrupt, snapshot, size, limit);
	tty_run(input, &out, body)
}

fn live_input<'input>(
	runner: &'input dyn Runner,
	signal_source: &'input dyn SignalSource,
	snapshot: Option<TerminalSize>,
	size: SizeHandle,
	limit: usize,
) -> (PausedInput<'input>, SharedBuffer) {
	let captured = captured_polling(sized_terminal(snapshot), size);
	let input = PausedInput {
		stdio: captured.stdio,
		mode: TTY,
		on_terminal: true,
		size: snapshot,
		limit: Some(limit),
		..PausedInput::plain(runner, signal_source)
	};
	(input, captured.out)
}
