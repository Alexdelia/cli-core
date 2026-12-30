use std::ops::ControlFlow;

use tokio::sync::watch;
use ui::{Stream, TerminalSize};

use super::bounded_run::BoundedRun;
use super::finished::End;
use super::group_probe::GroupProbe;
use super::held_terminal::HeldTerminal;
use super::open_task::OpenTask;
use super::output_capture::OutputCapture;
use super::passthrough_terminal::PassthroughTerminal;
use super::pending_chunk::PendingChunk;
use super::run_rule::RunRule;
use super::run_stop::RunStop;
use super::session_handle::Session;
use super::silence::Silence;
use super::stop_signal::{is_group_gone_at, is_still_stopping, terminate_leftover};
use super::task_outcome::{settled, stopped as stopped_reading};
use super::terminal_follow::{pressed, resize};
use crate::cancel::{Escalation, SoftStop, Step};
use crate::program::{Program, Wiring};
use crate::runner::{Child, ChildEvent, Leftover, LocalFuture, Signal};

struct TaskPump<'session> {
	escalation: Escalation<'session>,
	leftover_list: Vec<Leftover>,
	output: OutputCapture,
	pending: PendingChunk,
	probe: GroupProbe,
	rule: RunRule<'session>,
	session: &'session Session<'session>,
	silence: Silence,
	stop: Option<RunStop>,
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
				self.rule.hook.chunk_read(&chunk);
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
			}
			None if self.escalation.graced() && is_still_stopping(task.child()) => {
				self.probe.restart(clock);
			}
			None => return ControlFlow::Break(()),
		}
		ControlFlow::Continue(())
	}

	fn finish<'pump>(
		mut self,
		program: &'pump Program,
		task: &'pump mut OpenTask<'session>,
	) -> LocalFuture<'pump, BoundedRun>
	where
		'session: 'pump,
	{
		Box::pin(async move {
			if self.owns_leftover() {
				task.child().session_ended().await;
			}
			if let Some(quiet) = self.output.quiet() {
				quiet.end(&self.rule.hook);
			}
			drop(self.terminal);
			let exit = task.exit();
			let cancelled = self.escalation.cancelled();
			let stop = self.stop.filter(|_| !cancelled);
			let outcome = stop.map_or_else(
				|| settled(self.session, &self.rule.hook, exit, cancelled, program),
				RunStop::outcome,
			);
			task.settle(outcome);
			BoundedRun {
				finished: self.output.finished(task.id(), outcome, End::Exited(exit)),
				leftover_list: self.leftover_list,
				stop,
			}
		})
	}

	fn forced(&self) -> bool {
		self.stop.is_some() || self.escalation.cancelled()
	}

	fn leader_ended<'pump>(&'pump mut self, child: &'pump mut dyn Child) -> LocalFuture<'pump, ()> {
		Box::pin(async move {
			self.leftover_list = self.rule.leftover.look(child, self.forced()).await;
			if self.leftover_list.is_empty() {
				if self.owns_leftover() && !child.group_alive() {
					child.session_ended().await;
				}
			} else {
				let is_reached = terminate_leftover(child);
				self.escalation
					.sent(Signal::Terminate, !is_reached, self.session.clock());
			}
		})
	}

	fn new(
		session: &'session Session<'_>,
		program: &Program,
		rule: RunRule<'session>,
		held_terminal: Option<&HeldTerminal<'session>>,
		child: &mut dyn Child,
	) -> Self {
		let passing = program.wiring() == Wiring::Passthrough;
		let soft_stop = SoftStop::of(passing, program.interrupt_scope());
		Self {
			escalation: Escalation::new(session.token_tree())
				.stopping_softly(soft_stop)
				.waiting(rule.grace),
			leftover_list: Vec::new(),
			output: OutputCapture::of(program),
			pending: PendingChunk::default(),
			probe: GroupProbe::default(),
			rule,
			session,
			silence: Silence::default(),
			stop: None,
			terminal: held_terminal.map_or_else(PassthroughTerminal::idle, |held| {
				PassthroughTerminal::start(held.input(), child.take_input())
			}),
		}
	}

	fn owns_leftover(&self) -> bool {
		let owns_cancelled = self.output.is_quiet() || self.rule.leftover.is_ended();
		self.stop.is_some()
			|| !self.leftover_list.is_empty()
			|| (owns_cancelled && self.escalation.cancelled())
	}

	fn read_quietly(&mut self, stream: Stream, byte_list: &[u8], child: &mut dyn Child) {
		if let Some(quiet) = self.output.quiet()
			&& !quiet.keep(stream, byte_list, &self.rule.hook)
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
						if self.step(step, task).await.is_break() {
							break;
						}
					}
					stop = self.rule.stop_watch.due(), if self.escalation.running() => self.stop(stop, task.child()),
					() = self.silence.ended() => {
						session.journal().tick(clock.now(), task.id());
						self.silence.clear();
					}
					() = self.probe.due() => {
						if !is_still_stopping(task.child()) {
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
						let has_exited = matches!(event, Some(ChildEvent::Exited(_)));
						if self.event(event, task).is_break() {
							break;
						}
						if has_exited {
							self.leader_ended(task.child()).await;
						}
					}
				}
			}
		})
	}

	fn step<'pump>(
		&'pump mut self,
		step: Step,
		task: &'pump mut OpenTask<'session>,
	) -> LocalFuture<'pump, ControlFlow<()>> {
		Box::pin(async move {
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
						task.child().session_noted(signal).await;
					}
					let is_group_gone = is_group_gone_at(task.child(), signal);
					if (forced || self.owns_leftover()) && signal == Signal::Kill {
						task.child().session_ended().await;
					}
					self.escalation.sent(signal, is_group_gone, clock);
				}
				Step::StopReading => {
					let reading_end = stopped_reading(task.has_ended());
					tracing::debug!("{reading_end}");
					return ControlFlow::Break(());
				}
			}
			ControlFlow::Continue(())
		})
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
	rule: RunRule<'session>,
	size: watch::Receiver<Option<TerminalSize>>,
	held_terminal: Option<HeldTerminal<'session>>,
) -> LocalFuture<'session, BoundedRun> {
	Box::pin(async move {
		let mut pump = TaskPump::new(
			session,
			&program,
			rule,
			held_terminal.as_ref(),
			task.child(),
		);
		pump.run(&mut task, size).await;
		let run = pump.finish(&program, &mut task).await;
		drop(task);
		drop(held_terminal);
		run
	})
}
