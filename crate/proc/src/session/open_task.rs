use std::time::Duration;

use clock::Clock;
use ui::{ChildExit, TaskEnd, TaskId, TaskOutcome};

use super::session_handle::Session;
use crate::journal::Journal;
use crate::runner::{Child, Signal};

pub(super) struct OpenTask<'session> {
	child: Box<dyn Child + 'session>,
	clock: &'session dyn Clock,
	ended_at: Option<Duration>,
	exit: Option<ChildExit>,
	id: TaskId,
	journal: &'session Journal,
	settled: bool,
	started: Duration,
}

impl<'session> OpenTask<'session> {
	pub(super) fn child(&mut self) -> &mut (dyn Child + 'session) {
		&mut *self.child
	}

	pub(super) fn child_exited(&mut self, exit: Option<ChildExit>) {
		self.ended_at = Some(self.clock.elapsed());
		self.exit = exit;
	}

	pub(super) const fn exit(&self) -> Option<ChildExit> {
		self.exit
	}

	fn finish(&self, outcome: TaskOutcome) {
		let ended_at = self.ended_at.unwrap_or_else(|| self.clock.elapsed());
		let end = TaskEnd {
			outcome,
			duration: ended_at.saturating_sub(self.started),
			exit: self.exit,
		};
		self.journal.finish_task(self.clock.now(), self.id, end);
	}

	pub(super) const fn has_ended(&self) -> bool {
		self.ended_at.is_some()
	}

	pub(super) const fn id(&self) -> TaskId {
		self.id
	}

	fn kill(&mut self) {
		if let Err(error) = self.child.signal(Signal::Kill) {
			tracing::debug!("cannot kill the process group of a dropped run: {error}");
		}
	}

	fn leaves_process(&mut self) -> bool {
		let exited = self.has_ended() || self.child.has_exited();
		!exited || self.child.group_alive()
	}

	pub(super) fn new(
		session: &'session Session<'_>,
		child: Box<dyn Child + 'session>,
		id: TaskId,
		started: Duration,
	) -> Self {
		Self {
			child,
			clock: session.clock(),
			ended_at: None,
			exit: None,
			id,
			journal: session.journal(),
			settled: false,
			started,
		}
	}

	pub(super) fn settle(&mut self, outcome: TaskOutcome) {
		self.settled = true;
		self.finish(outcome);
	}
}

impl Drop for OpenTask<'_> {
	fn drop(&mut self) {
		if self.settled {
			return;
		}
		self.child.note_session(Signal::Kill);
		if self.leaves_process() {
			self.kill();
		}
		self.child.kill_session();
		self.finish(TaskOutcome::Skipped);
	}
}
