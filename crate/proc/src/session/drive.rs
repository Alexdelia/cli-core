use std::io;
use std::ops::ControlFlow;
use std::time::Duration;

use clock::Clock;
use rustix::io::Errno;
use tokio::sync::watch;
use ui::{ChildExit, TaskEnd, TaskId, TerminalSize};

use super::finished::{End, Finished};
use super::group_probe::GroupProbe;
use super::held_terminal::HeldTerminal;
use super::passthrough_terminal::{PassthroughTerminal, TerminalEvent};
use super::pending_chunk::PendingChunk;
use super::run_hook::RunHook;
use super::session_handle::Session;
use super::silence::Silence;
use super::stdout_capture::StdoutCapture;
use super::task_outcome::{settled, stopped};
use crate::cancel::{Escalation, SoftStop, Step};
use crate::program::{Program, Wiring};
use crate::runner::{Child, ChildEvent, LocalFuture};
use crate::signal_source::Interrupt;

pub(super) struct Driven<'session> {
	hook: RunHook<'session>,
	id: TaskId,
	program: Program,
	started: Duration,
}

impl<'session> Driven<'session> {
	pub(super) const fn new(
		hook: RunHook<'session>,
		id: TaskId,
		program: Program,
		started: Duration,
	) -> Self {
		Self {
			hook,
			id,
			program,
			started,
		}
	}
}

struct TaskPump<'session> {
	ended: Option<(Option<ChildExit>, Duration)>,
	escalation: Escalation<'session>,
	pending: PendingChunk,
	probe: GroupProbe,
	silence: Silence,
	stdout: StdoutCapture,
	terminal: PassthroughTerminal<'session>,
}

impl<'session> TaskPump<'session> {
	fn event(
		&mut self,
		event: Option<ChildEvent>,
		child: &dyn Child,
		session: &Session<'_>,
		hook: &RunHook<'_>,
	) -> ControlFlow<()> {
		let clock = session.clock();
		match event {
			Some(ChildEvent::Chunk(chunk)) => {
				self.stdout.keep(&chunk);
				hook.chunk_read(&chunk);
				if self.stdout.journals(&chunk) {
					self.pending.hold(session.journal(), clock.now(), chunk);
				}
				self.silence.restart(clock);
			}
			Some(ChildEvent::Raw(byte_list)) => {
				self.pending
					.hold_raw(session.journal(), clock.now(), byte_list);
			}
			Some(ChildEvent::ReadFailed { stream, message }) => {
				tracing::debug!("cannot read {stream:?}: {message}");
			}
			Some(ChildEvent::Exited(exit)) => {
				self.ended = Some((exit, clock.elapsed()));
				self.escalation.child_exited();
				self.terminal.stop();
			}
			None if self.escalation.graced() && child.group_alive() => self.probe.restart(clock),
			None => return ControlFlow::Break(()),
		}
		ControlFlow::Continue(())
	}

	fn finish(
		self,
		session: &Session<'_>,
		hook: &RunHook<'_>,
		program: &Program,
		id: TaskId,
		started: Duration,
	) -> Finished {
		let clock = session.clock();
		drop(self.terminal);
		let (exit, exited_at) = self.ended.unwrap_or_else(|| (None, clock.elapsed()));
		let outcome = settled(session, hook, exit, self.escalation.cancelled(), program);
		let end = TaskEnd {
			outcome,
			duration: exited_at.saturating_sub(started),
			exit,
		};
		session.journal().finish_task(clock.now(), id, end);
		Finished {
			id,
			outcome,
			end: End::Exited(exit),
			stdout: self.stdout.into_bytes(),
		}
	}

	fn new(
		session: &'session Session<'_>,
		program: &Program,
		held_terminal: Option<&HeldTerminal<'session>>,
		child: &mut dyn Child,
	) -> Self {
		let passing = program.wiring() == Wiring::Passthrough;
		let soft_stop = SoftStop::of(passing, program.interrupt_scope());
		Self {
			ended: None,
			escalation: Escalation::new(session.token_tree()).stopping_softly(soft_stop),
			pending: PendingChunk::default(),
			probe: GroupProbe::default(),
			silence: Silence::default(),
			stdout: StdoutCapture::of(program),
			terminal: held_terminal.map_or_else(PassthroughTerminal::idle, |held| {
				PassthroughTerminal::start(held.input(), child.take_input())
			}),
		}
	}

	fn step(&mut self, step: Step, child: &mut dyn Child, clock: &dyn Clock) -> ControlFlow<()> {
		match step {
			Step::LeaderSignal(signal, leader_side) => {
				if let Err(error) = leader_side.send(child, signal) {
					tracing::debug!("cannot send {signal:?} to the leader: {error}");
				}
				self.escalation.sent(signal, false, clock);
			}
			Step::Signal(signal) => {
				let sent = child.signal(signal);
				if let Some(error) = sent.as_ref().err() {
					tracing::debug!("cannot send {signal:?} to the process group: {error}");
				}
				self.escalation.sent(signal, group_gone(&sent), clock);
			}
			Step::StopReading => {
				tracing::debug!("{}", stopped(self.ended.is_some()));
				return ControlFlow::Break(());
			}
		}
		ControlFlow::Continue(())
	}
}

pub(super) fn drive<'session>(
	session: &'session Session<'_>,
	task: Driven<'session>,
	mut child: Box<dyn Child + 'session>,
	mut size: watch::Receiver<Option<TerminalSize>>,
	held_terminal: Option<HeldTerminal<'session>>,
) -> LocalFuture<'session, Finished> {
	let clock = session.clock();
	Box::pin(async move {
		let Driven {
			hook,
			id,
			program,
			started,
		} = task;
		let mut pump = TaskPump::new(session, &program, held_terminal.as_ref(), &mut *child);
		loop {
			tokio::select! {
				biased;
				step = pump.escalation.due() => {
					if pump.step(step, &mut *child, clock).is_break() {
						break;
					}
				}
				() = pump.silence.ended() => {
					session.journal().tick(clock.now(), id);
					pump.silence.clear();
				}
				() = pump.probe.due() => {
					if !child.group_alive() {
						break;
					}
					pump.probe.restart(clock);
				}
				(at, output, permit) = pump.pending.admitted() => {
					output.send(session.journal(), at, id, permit);
				}
				Ok(()) = size.changed() => resize(&mut *child, *size.borrow_and_update()),
				event = pump.terminal.next() => pressed(session, &mut pump.terminal, event),
				() = session.token_tree().run().cancelled(), if pump.terminal.active() => {
					pump.terminal.stop();
				}
				event = child.next(), if !pump.probe.waiting() && !pump.pending.waiting() => {
					if pump.event(event, &*child, session, &hook).is_break() {
						break;
					}
				}
			}
		}
		drop(child);
		let finished = pump.finish(session, &hook, &program, id, started);
		drop(held_terminal);
		finished
	})
}

fn group_gone(sent: &io::Result<()>) -> bool {
	sent.as_ref().err().and_then(Errno::from_io_error) == Some(Errno::SRCH)
}

fn pressed(session: &Session<'_>, terminal: &mut PassthroughTerminal<'_>, event: TerminalEvent) {
	match event {
		TerminalEvent::InputEnd => terminal.stop(),
		TerminalEvent::Key(key) => {
			if terminal.forward(&key, session.clock()) {
				session.token_tree().interrupt(Interrupt::Interrupt);
			}
		}
		TerminalEvent::StillAlive => session.token_tree().interrupt(Interrupt::Interrupt),
	}
}

fn resize(child: &mut dyn Child, size: Option<TerminalSize>) {
	if let Some(resized) = size
		&& let Err(error) = child.resize(resized)
	{
		tracing::debug!("cannot resize the terminal: {error}");
	}
}
