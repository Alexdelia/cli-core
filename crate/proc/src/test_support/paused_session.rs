use std::io::{self, Write};
use std::time::Duration;

use clock::Clock;
use tracing_subscriber::filter::Targets;
use ui::test_support::preset_mode::TTY;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{Stdio, TerminalSize, label, resource};

use super::gate::Gate;
use super::gate_opening_interrupt::GateOpeningInterrupt;
use super::paused_input::{EventWriterOpener, PausedInput, sized_terminal};
use super::paused_run::{HeldRun, PausedRun, TtyRun, paused_run, run, tty_run};
use super::run_input::stdio;
use super::scripted_interrupt::ScriptedInterrupt;
use crate::diagnostic::PreSessionBuffer;
use crate::journal::QUEUE_BYTE_LIMIT;
use crate::runner::Runner;
use crate::session::{Session, SessionEnd, SessionError};
use crate::signal_source::{Interrupt, SignalSource};

const HELD_UNTIL: Duration = Duration::from_hours(1);

pub(crate) fn paused_session<T>(
	runner: &dyn Runner,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	paused_session_interrupted(runner, Vec::new(), body)
}

#[cfg(feature = "report")]
pub(crate) fn paused_report_session<T>(
	runner: &dyn Runner,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		report: Some(ui::ReportConfig::default()),
		..PausedInput::plain(runner, &interrupt)
	};
	paused_run(input, body)
}

pub(crate) fn manual_clock_session<T>(
	runner: &dyn Runner,
	clock: &dyn Clock,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		clock: Some(clock),
		..PausedInput::plain(runner, &interrupt)
	};
	paused_run(input, body)
}

pub(crate) fn paused_session_traced<T>(
	runner: &dyn Runner,
	log_filter: Targets,
	pre_session: PreSessionBuffer,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		log_filter,
		pre_session,
		..PausedInput::plain(runner, &interrupt)
	};
	paused_run(input, body)
}

pub(crate) fn paused_session_interrupted<T>(
	runner: &dyn Runner,
	interrupt_list: Vec<(Duration, Interrupt)>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(interrupt_list);
	paused_run(PausedInput::plain(runner, &interrupt), body)
}

pub(crate) fn paused_terminal_session<T>(
	runner: &dyn Runner,
	size: Option<TerminalSize>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		stdio: Stdio::new(
			Box::new(io::sink()),
			Box::new(io::sink()),
			sized_terminal(size),
		),
		on_terminal: true,
		size,
		..PausedInput::plain(runner, &interrupt)
	};
	paused_run(input, body)
}

pub(crate) fn paused_session_prompted<T>(
	runner: &dyn Runner,
	stdio: Stdio,
	interrupt_list: Vec<(Duration, Interrupt)>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let interrupt = ScriptedInterrupt::new(interrupt_list);
	let input = PausedInput {
		stdio,
		..PausedInput::plain(runner, &interrupt)
	};
	paused_run(input, body)
}

pub(crate) fn paused_session_with_event_opener<T>(
	runner: &dyn Runner,
	event_opener: &EventWriterOpener,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> Result<SessionEnd<T>, SessionError> {
	let interrupt = ScriptedInterrupt::new(Vec::new());
	let input = PausedInput {
		event_opener: Some(event_opener),
		..PausedInput::plain(runner, &interrupt)
	};
	run(input, body).0
}

pub(crate) fn paused_session_listening<T>(
	runner: &dyn Runner,
	signal_source: &dyn SignalSource,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> Result<SessionEnd<T>, SessionError> {
	run(PausedInput::plain(runner, signal_source), body).0
}

pub(crate) fn paused_session_through<T>(
	runner: &dyn Runner,
	signal_source: &dyn SignalSource,
	out: Box<dyn Write + Send>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let input = PausedInput {
		stdio: stdio(out),
		..PausedInput::plain(runner, signal_source)
	};
	paused_run(input, body)
}

pub(crate) fn paused_session_held<T>(
	runner: &dyn Runner,
	interrupt_list: Vec<(Duration, Interrupt)>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> HeldRun<T> {
	paused_session_held_within(runner, interrupt_list, QUEUE_BYTE_LIMIT, body)
}

pub(crate) fn paused_session_held_within<T>(
	runner: &dyn Runner,
	interrupt_list: Vec<(Duration, Interrupt)>,
	limit: usize,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> HeldRun<T> {
	let gate = Gate::default();
	let entered = gate.clone();
	let interrupt = GateOpeningInterrupt::new(interrupt_list, HELD_UNTIL, gate.clone());
	let input = PausedInput {
		stdio: stdio(Box::new(gate.clone())),
		limit: Some(limit),
		..PausedInput::plain(runner, &interrupt)
	};
	let run = paused_run(input, async move |session| {
		session.info(None, vec![resource::label(label!("held"))]);
		entered.wait_entered();
		body(session).await
	});
	HeldRun {
		run,
		out: gate.text(),
	}
}

pub(crate) fn paused_tty_session<T>(
	runner: &dyn Runner,
	interrupt_list: Vec<(Duration, Interrupt)>,
	size: TerminalSize,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let interrupt = ScriptedInterrupt::new(interrupt_list);
	let out = SharedBuffer::default();
	let input = PausedInput {
		stdio: Stdio::new(
			Box::new(out.clone()),
			Box::new(io::sink()),
			sized_terminal(Some(size)),
		),
		mode: TTY,
		on_terminal: true,
		..PausedInput::plain(runner, &interrupt)
	};
	tty_run(input, &out, body)
}
