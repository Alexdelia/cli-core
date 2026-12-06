use std::fmt::{self, Debug, Formatter};
use std::path::PathBuf;

use jiff::Timestamp;

use super::{FollowedEnd, Frame, Projection, RunState, TaskGroup};
use crate::event::{ChildExit, Event, FollowEnd, Record, TaskId, TaskOutcome, TerminalSize};
use crate::styled_line::StyledLine;

pub(crate) struct TaskFilter {
	end: FollowedEnd,
	group: TaskGroup,
	inner: Box<dyn Projection>,
	view: RunState,
	windowed: bool,
}

impl TaskFilter {
	pub(crate) fn new(
		label_prefix: &str,
		started: Timestamp,
		run_dir: PathBuf,
		windowed: bool,
		inner: Box<dyn Projection>,
		end: FollowedEnd,
	) -> Self {
		Self {
			end,
			group: TaskGroup::new(label_prefix, started),
			inner,
			view: RunState::new(run_dir),
			windowed,
		}
	}

	fn record_end(&self, id: TaskId, outcome: TaskOutcome, exit: Option<ChildExit>) {
		if let Some(end) = self
			.view
			.task(id)
			.and_then(|task| FollowEnd::of(outcome, exit, task.label()))
		{
			self.end.record(end);
		}
	}

	fn run_tick(&mut self, record: &Record) -> Frame {
		if record.event != Event::Tick {
			return Frame::default();
		}
		let _line = self.view.observe(record);
		self.inner.apply(&self.view, record, None)
	}

	fn skip(&mut self, record: &Record) -> Frame {
		if let Event::TaskStarted {
			command: _command,
			invocation: _invocation,
			label,
			transform: _transform,
		} = record.event.clone()
		{
			self.view.reserve_log_name(&label);
		}
		Frame::default()
	}
}

impl Debug for TaskFilter {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("TaskFilter")
			.field("group", &self.group)
			.field("windowed", &self.windowed)
			.finish_non_exhaustive()
	}
}

impl Projection for TaskFilter {
	fn abandon(&mut self) -> Frame {
		self.inner.abandon()
	}

	fn apply(&mut self, _state: &RunState, record: &Record, _line: Option<&StyledLine>) -> Frame {
		let Some(id) = record.task else {
			return self.run_tick(record);
		};
		if !self.group.admits(record) {
			return self.skip(record);
		}
		let line = self.view.observe(record);
		if let Event::TaskFinished {
			duration_ms: _duration_ms,
			exit,
			outcome,
		} = record.event
		{
			self.record_end(id, outcome, exit);
		}
		self.inner.apply(&self.view, record, line.as_ref())
	}

	fn erase_live(&mut self) -> Frame {
		self.inner.erase_live()
	}

	fn resize(&mut self, size: Option<TerminalSize>) -> Frame {
		let view_size = size.filter(|_| self.windowed);
		if view_size == self.view.size() {
			return Frame::default();
		}
		self.view.set_size(view_size);
		self.inner.redraw_live(&self.view)
	}
}
