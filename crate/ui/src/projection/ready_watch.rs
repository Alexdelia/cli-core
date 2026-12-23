use std::fmt::{self, Debug, Formatter};

use super::{Frame, Projection, ReadySeen, RunState};
use crate::event::{ChildExit, Event, FollowEnd, Record, TaskId, TaskOutcome, TerminalSize};
use crate::leaf::Leaf as _;
use crate::resource::Ready;
use crate::styled_line::StyledLine;

pub(crate) struct ReadyWatch {
	inner: Box<dyn Projection>,
	seen: ReadySeen,
}

impl ReadyWatch {
	pub(crate) fn new(inner: Box<dyn Projection>, seen: ReadySeen) -> Self {
		Self { inner, seen }
	}

	fn observe(&self, state: &RunState, record: &Record) {
		if let Event::TaskFinished {
			duration_ms: _duration_ms,
			exit,
			outcome,
		} = record.event
		{
			self.record_end(state, record.task, outcome, exit);
		}
		if matches!(record.event, Event::Info(_)) && holds_ready(record.event.clone()) {
			self.seen.mark_ready();
		}
	}

	fn record_end(
		&self,
		state: &RunState,
		task: Option<TaskId>,
		outcome: TaskOutcome,
		exit: Option<ChildExit>,
	) {
		if let Some(end) = task
			.and_then(|id| state.task(id))
			.and_then(|finished| FollowEnd::of(outcome, exit, finished.label()))
		{
			self.seen.record(end);
		}
	}
}

impl Debug for ReadyWatch {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("ReadyWatch").finish_non_exhaustive()
	}
}

impl Projection for ReadyWatch {
	fn abandon(&mut self) -> Frame {
		self.inner.abandon()
	}

	fn apply(&mut self, state: &RunState, record: &Record, line: Option<&StyledLine>) -> Frame {
		self.observe(state, record);
		self.inner.apply(state, record, line)
	}

	fn end_live(&mut self) -> Frame {
		self.inner.end_live()
	}

	fn erase_live(&mut self) -> Frame {
		self.inner.erase_live()
	}

	fn hold_live(&mut self) -> Frame {
		self.inner.hold_live()
	}

	fn redraw_live(&mut self, state: &RunState) -> Frame {
		self.inner.redraw_live(state)
	}

	fn release_live(&mut self, state: &RunState) -> Frame {
		self.inner.release_live(state)
	}

	fn resize(&mut self, size: Option<TerminalSize>) -> Frame {
		self.inner.resize(size)
	}

	fn settle_live(&mut self, state: &RunState) -> Frame {
		self.inner.settle_live(state)
	}
}

fn holds_ready(event: Event) -> bool {
	matches!(event, Event::Info(fragment_list) if fragment_list.iter().any(|fragment| fragment.path() == Ready::PATH))
}
