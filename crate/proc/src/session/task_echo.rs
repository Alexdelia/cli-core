use std::collections::BTreeMap;
use std::time::Duration;

use jiff::Timestamp;
use ui::resource::Command;
use ui::{
	ChildExit, ChildLine, Event, Invocation, Label, Record, Stream, TaskEnd, TaskGroup, TaskId,
	TaskOutcome, TaskStart,
};

use super::hold::Hold;
use super::session_handle::Session;
use crate::runner::ChildChunk;

struct EchoedTask<'session> {
	id: TaskId,
	running: Option<Hold<'session>>,
	started: Duration,
}

pub(super) struct TaskEcho<'session> {
	echoed_by_leader: BTreeMap<u32, EchoedTask<'session>>,
	group: TaskGroup,
}

impl<'session> TaskEcho<'session> {
	pub(super) fn abandon(self, session: &Session<'_>) {
		let now = session.clock().now();
		let elapsed = session.clock().elapsed();
		for task in self
			.echoed_by_leader
			.into_values()
			.filter(|task| task.running.is_some())
		{
			let end = TaskEnd {
				outcome: TaskOutcome::Skipped,
				duration: elapsed.saturating_sub(task.started),
				exit: None,
			};
			session.journal().finish_task(now, task.id, end);
		}
	}

	fn chunk(&self, leader: u32, chunk: ChildChunk) -> Option<(TaskId, ChildChunk)> {
		self.echoed_by_leader
			.get(&leader)
			.map(|task| (task.id, chunk))
	}

	pub(super) fn echoed(
		&mut self,
		session: &'session Session<'_>,
		record: &Record,
	) -> Option<(TaskId, ChildChunk)> {
		let leader = record.task?;
		if !self.group.admits(record) {
			return None;
		}
		self.relay(session, leader.0, record.event.clone())
	}

	fn finish(&mut self, session: &Session<'_>, leader: u32, end: TaskEnd) {
		self.with_task(leader, |task| {
			task.running = None;
			session
				.journal()
				.finish_task(session.clock().now(), task.id, end);
		});
	}

	pub(super) fn new(label_prefix: &str, started: Timestamp) -> Self {
		Self {
			group: TaskGroup::new(label_prefix, started),
			echoed_by_leader: BTreeMap::new(),
		}
	}

	fn relay(
		&mut self,
		session: &'session Session<'_>,
		leader: u32,
		event: Event,
	) -> Option<(TaskId, ChildChunk)> {
		let journal = session.journal();
		let now = session.clock().now();
		match event {
			Event::TaskStarted {
				command,
				invocation,
				label,
				transform: _transform,
			} => self.start(session, leader, (label, command, invocation)),
			Event::TaskOutput { stream, line } => {
				return self.chunk(leader, line_chunk(stream, line));
			}
			Event::TaskPartial { stream, line } => {
				return self.chunk(leader, partial_chunk(stream, line));
			}
			Event::Tick => self.with_task(leader, |task| journal.tick(now, task.id)),
			Event::Info(fragment_list) => self.with_task(leader, |task| {
				journal.info(now, Some(task.id), fragment_list);
			}),
			Event::Warn(notice) | Event::Error(notice) => self.with_task(leader, |task| {
				journal.warn(now, Some(task.id), notice);
			}),
			Event::TaskFact { fact } => {
				self.with_task(leader, |task| journal.fact(now, task.id, fact));
			}
			Event::TaskFinished {
				duration_ms,
				exit,
				outcome,
			} => self.finish(session, leader, echoed_end(duration_ms, exit, outcome)),
			Event::Debug {
				level: _level,
				message: _message,
				target: _target,
			} => {}
			Event::Resized(_) | Event::RunStarted(_) => {}
			Event::Summary {
				cached: _cached,
				duration_ms: _duration_ms,
				failed: _failed,
				outcome: _outcome,
				passed: _passed,
				skipped: _skipped,
				total: _total,
				waiting: _waiting,
			} => {}
			#[cfg(feature = "report")]
			_ => {}
		}
		None
	}

	fn start(
		&mut self,
		session: &'session Session<'_>,
		leader: u32,
		(label, command, invocation): (Label, Option<Command>, Option<Invocation>),
	) {
		let start = TaskStart {
			label,
			command,
			invocation,
		};
		let started = session.journal().start(session.clock().now(), start);
		self.echoed_by_leader.extend(started.map(|id| {
			let task = EchoedTask {
				id,
				started: session.clock().elapsed(),
				running: Some(session.running().enter()),
			};
			(leader, task)
		}));
	}

	fn with_task<F>(&mut self, leader: u32, act: F)
	where
		F: FnOnce(&mut EchoedTask<'session>),
	{
		let () = self.echoed_by_leader.get_mut(&leader).map_or((), act);
	}
}

const fn echoed_end(duration_ms: u64, exit: Option<ChildExit>, outcome: TaskOutcome) -> TaskEnd {
	let (echoed_outcome, echoed_exit) = match outcome {
		TaskOutcome::Failed => (TaskOutcome::Skipped, None),
		TaskOutcome::Passed | TaskOutcome::Skipped => (outcome, exit),
	};
	TaskEnd {
		outcome: echoed_outcome,
		duration: Duration::from_millis(duration_ms),
		exit: echoed_exit,
	}
}

fn line_chunk(stream: Stream, line: ChildLine) -> ChildChunk {
	ChildChunk {
		stream,
		line_list: vec![line],
		partial: None,
	}
}

const fn partial_chunk(stream: Stream, line: ChildLine) -> ChildChunk {
	ChildChunk {
		stream,
		line_list: Vec::new(),
		partial: Some(line),
	}
}
