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
use super::run_end::RunEnd;
use super::run_hook::RunHook;
use super::run_rule::RunRule;
use super::run_stop::RunStop;
use super::session_handle::Session;
use super::silence::Silence;
use super::stop_watch::StopWatch;
use super::task_outcome::settled;
use super::terminal_follow::{pressed, resize};
use crate::cancel::{Escalation, SoftStop};
use crate::program::{Program, Wiring};
use crate::runner::{Child, ChildEvent, LocalFuture};

struct TaskPump<'session> {
	end: RunEnd<'session>,
	hook: RunHook<'session>,
	output: OutputCapture,
	pending: PendingChunk,
	session: &'session Session<'session>,
	silence: Silence,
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
				self.end.escalation.child_exited();
				self.terminal.stop();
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
			if self.end.owns_leftover() {
				task.child().session_ended().await;
			}
			if let Some(quiet) = self.output.quiet() {
				quiet.end(&self.hook);
			}
			drop(self.terminal);
			let exit = task.exit();
			let cancelled = self.end.escalation.cancelled();
			let stop = self.end.stop.filter(|_| !cancelled);
			let outcome = stop.map_or_else(
				|| settled(self.session, &self.hook, exit, cancelled, program),
				RunStop::outcome,
			);
			task.settle(outcome);
			BoundedRun {
				finished: self.output.finished(task.id(), outcome, End::Exited(exit)),
				leftover_list: self.end.leftover.into_told_list(),
				stop,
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
		let output = OutputCapture::of(program);
		Self {
			end: RunEnd {
				clock: session.clock(),
				escalation: Escalation::new(session.token_tree())
					.stopping_softly(soft_stop)
					.waiting(rule.grace),
				is_quiet: output.is_quiet(),
				leftover: rule.leftover,
				probe: GroupProbe::default(),
				stop: None,
			},
			hook: rule.hook,
			output,
			pending: PendingChunk::default(),
			session,
			silence: Silence::default(),
			stop_watch: rule.stop_watch,
			terminal: held_terminal.map_or_else(PassthroughTerminal::idle, |held| {
				PassthroughTerminal::start(held.input(), child.take_input())
			}),
		}
	}

	fn read_quietly(&mut self, stream: Stream, byte_list: &[u8], child: &mut dyn Child) {
		if let Some(quiet) = self.output.quiet()
			&& !quiet.keep(stream, byte_list, &self.hook)
			&& self.end.stop.is_none()
		{
			self.end.stop_for(RunStop::OutputLimit, child.has_exited());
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
					step = self.end.escalation.due(), if !self.end.leftover.in_its_moment() => {
						if self.end.step(step, task).await.is_break() {
							break;
						}
					}
					stop = self.stop_watch.due(), if self.end.escalation.running() => self.end.stop(stop, task.child()),
					() = self.silence.ended() => {
						session.journal().tick(clock.now(), task.id());
						self.silence.clear();
					}
					() = self.end.probe.due() => {
						if !self.end.goes_on(task.child()).await {
							break;
						}
					}
					() = self.end.leftover.due() => {
						if self.end.leftover_due(task.child()).await.is_break() {
							break;
						}
					}
					(at, output, permit) = self.pending.admitted() => {
						output.send(session.journal(), at, task.id(), permit);
					}
					Ok(()) = size.changed() => resize(task.child(), *size.borrow_and_update()),
					event = self.terminal.next() => pressed(session, &mut self.terminal, event),
					() = session.token_tree().run().cancelled(), if self.terminal.active() => {
						self.terminal.stop();
					}
					event = task.child().next(), if !self.end.probe.waiting() && !self.pending.waiting() => {
						let has_exited = matches!(event, Some(ChildEvent::Exited(_)));
						let has_closed = self.event(event, task).is_break();
						if has_closed && !(self.end.has_begun() && self.end.goes_on(task.child()).await) {
							break;
						}
						if has_exited {
							self.end.leader_ended(task.child()).await;
						}
					}
				}
			}
		})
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
