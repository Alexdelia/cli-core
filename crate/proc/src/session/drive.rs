use std::io;
use std::ops::ControlFlow;

use rustix::io::Errno;
use tokio::sync::watch;
use ui::{Stream, TerminalSize};

use super::bounded_run::BoundedRun;
use super::finished::End;
use super::group_probe::GroupProbe;
use super::held_terminal::HeldTerminal;
use super::open_task::OpenTask;
use super::output_capture::OutputCapture;
use super::passthrough_terminal::{PassthroughTerminal, TerminalEvent};
use super::pending_chunk::PendingChunk;
use super::run_hook::RunHook;
use super::run_stop::RunStop;
use super::session_handle::Session;
use super::silence::Silence;
use super::stop_watch::StopWatch;
use super::task_outcome::{settled, stopped as stopped_reading};
use crate::cancel::{Escalation, SoftStop, Step};
use crate::program::{Program, Wiring};
use crate::runner::{Child, ChildEvent, LocalFuture, Signal};
use crate::signal_source::Interrupt;

struct TaskPump<'session> {
	escalation: Escalation<'session>,
	hook: RunHook<'session>,
	output: OutputCapture,
	pending: PendingChunk,
	probe: GroupProbe,
	session: &'session Session<'session>,
	silence: Silence,
	stop: Option<RunStop>,
	stop_watch: StopWatch<'session>,
	terminal: PassthroughTerminal<'session>,
}

impl<'session> TaskPump<'session> {
	fn event(&mut self, event: Option<ChildEvent>, task: &mut OpenTask<'_>) -> ControlFlow<()> {
		let clock = self.session.clock();
		let journal = self.session.journal();
		match event {
			Some(ChildEvent::Bytes { byte_list, stream }) => {
				self.read_quietly(stream, &byte_list, task.child());
			}
			Some(ChildEvent::Chunk(chunk)) if self.output.is_quiet() => {
				self.read_quietly(chunk.stream, &chunk.terminated_byte_list(), task.child());
			}
			Some(ChildEvent::Chunk(chunk)) => {
				self.output.keep(&chunk);
				self.hook.chunk_read(&chunk);
				if self.output.journals(&chunk) {
					self.pending.hold(journal, clock.now(), chunk);
				}
				self.silence.restart(clock);
			}
			Some(ChildEvent::Raw(byte_list)) => {
				self.pending.hold_raw(journal, clock.now(), byte_list);
			}
			Some(ChildEvent::ReadFailed { stream, message }) => {
				tracing::debug!("cannot read {stream:?}: {message}");
			}
			Some(ChildEvent::Exited(exit)) => {
				task.child_exited(exit);
				self.escalation.child_exited();
				self.terminal.stop();
				if self.owns_leftover() && !task.child().group_alive() {
					task.child().kill_session();
				}
			}
			None if self.escalation.graced() && task.child().group_alive() => {
				self.probe.restart(clock);
			}
			None => return ControlFlow::Break(()),
		}
		ControlFlow::Continue(())
	}

	fn finish(mut self, program: &Program, task: &mut OpenTask<'_>) -> BoundedRun {
		if self.owns_leftover() {
			task.child().kill_session();
		}
		if let Some(quiet) = self.output.quiet() {
			quiet.end(&self.hook);
		}
		drop(self.terminal);
		let exit = task.exit();
		let cancelled = self.escalation.cancelled();
		let stop = self.stop.filter(|_| !cancelled);
		let outcome = stop.map_or_else(
			|| settled(self.session, &self.hook, exit, cancelled, program),
			RunStop::outcome,
		);
		task.settle(outcome);
		BoundedRun {
			finished: self.output.finished(task.id(), outcome, End::Exited(exit)),
			stop,
		}
	}

	fn forced(&self) -> bool {
		self.stop.is_some() || self.escalation.cancelled()
	}

	fn new(
		session: &'session Session<'_>,
		program: &Program,
		hook: RunHook<'session>,
		stop_watch: StopWatch<'session>,
		held_terminal: Option<&HeldTerminal<'session>>,
		child: &mut dyn Child,
	) -> Self {
		let passing = program.wiring() == Wiring::Passthrough;
		let soft_stop = SoftStop::of(passing, program.interrupt_scope());
		Self {
			escalation: Escalation::new(session.token_tree()).stopping_softly(soft_stop),
			hook,
			output: OutputCapture::of(program),
			pending: PendingChunk::default(),
			probe: GroupProbe::default(),
			session,
			silence: Silence::default(),
			stop: None,
			stop_watch,
			terminal: held_terminal.map_or_else(PassthroughTerminal::idle, |held| {
				PassthroughTerminal::start(held.input(), child.take_input())
			}),
		}
	}

	fn owns_leftover(&self) -> bool {
		self.stop.is_some() || (self.output.is_quiet() && self.escalation.cancelled())
	}

	fn read_quietly(&mut self, stream: Stream, byte_list: &[u8], child: &mut dyn Child) {
		if let Some(quiet) = self.output.quiet()
			&& !quiet.keep(stream, byte_list, &self.hook)
			&& self.stop.is_none()
		{
			self.stop_for(RunStop::OutputLimit, child.has_exited());
		}
	}

	fn run<'pump>(
		&'pump mut self,
		task: &'pump mut OpenTask<'session>,
		mut size: watch::Receiver<Option<TerminalSize>>,
	) -> LocalFuture<'pump, ()> {
		let session = self.session;
		let clock = session.clock();
		Box::pin(async move {
			loop {
				tokio::select! {
					biased;
					step = self.escalation.due() => {
						if self.step(step, task).is_break() {
							break;
						}
					}
					stop = self.stop_watch.due(), if self.escalation.running() => self.stop(stop, task.child()),
					() = self.silence.ended() => {
						session.journal().tick(clock.now(), task.id());
						self.silence.clear();
					}
					() = self.probe.due() => {
						if !task.child().group_alive() {
							break;
						}
						self.probe.restart(clock);
					}
					(at, output, permit) = self.pending.admitted() => {
						output.send(session.journal(), at, task.id(), permit);
					}
					Ok(()) = size.changed() => resize(task.child(), *size.borrow_and_update()),
					event = self.terminal.next() => pressed(session, &mut self.terminal, event),
					() = session.token_tree().run().cancelled(), if self.terminal.active() => {
						self.terminal.stop();
					}
					event = task.child().next(), if !self.probe.waiting() && !self.pending.waiting() => {
						if self.event(event, task).is_break() {
							break;
						}
					}
				}
			}
		})
	}

	fn step(&mut self, step: Step, task: &mut OpenTask<'_>) -> ControlFlow<()> {
		let clock = self.session.clock();
		match step {
			Step::LeaderSignal(signal, leader_side) => {
				if let Err(error) = leader_side.send(task.child(), signal) {
					tracing::debug!("cannot send {signal:?} to the leader: {error}");
				}
				self.escalation.sent(signal, false, clock);
			}
			Step::Signal(signal) => {
				let forced = self.forced();
				if forced {
					task.child().note_session(signal);
				}
				let sent = task.child().signal(signal);
				if forced && signal == Signal::Kill {
					task.child().kill_session();
				}
				if let Some(error) = sent.as_ref().err() {
					tracing::debug!("cannot send {signal:?} to the process group: {error}");
				}
				self.escalation.sent(signal, group_gone(&sent), clock);
			}
			Step::StopReading => {
				let reading_end = stopped_reading(task.has_ended());
				tracing::debug!("{reading_end}");
				return ControlFlow::Break(());
			}
		}
		ControlFlow::Continue(())
	}

	fn stop(&mut self, stop: RunStop, child: &mut dyn Child) {
		if !child.has_exited() {
			self.stop_for(stop, false);
		}
	}

	fn stop_for(&mut self, stop: RunStop, exited: bool) {
		let reason = stop.reason();
		tracing::debug!("{reason}");
		self.stop = Some(stop);
		if !exited && self.escalation.running() {
			self.escalation.terminate();
		}
	}
}

pub(super) fn drive<'session>(
	session: &'session Session<'_>,
	mut task: OpenTask<'session>,
	program: Program,
	hook: RunHook<'session>,
	stop_watch: StopWatch<'session>,
	size: watch::Receiver<Option<TerminalSize>>,
	held_terminal: Option<HeldTerminal<'session>>,
) -> LocalFuture<'session, BoundedRun> {
	Box::pin(async move {
		let mut pump = TaskPump::new(
			session,
			&program,
			hook,
			stop_watch,
			held_terminal.as_ref(),
			task.child(),
		);
		pump.run(&mut task, size).await;
		let run = pump.finish(&program, &mut task);
		drop(task);
		drop(held_terminal);
		run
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
