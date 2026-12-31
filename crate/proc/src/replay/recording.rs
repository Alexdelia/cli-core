use std::collections::HashMap;
use std::time::Duration;

use jiff::Timestamp;
use ui::{ChildExit, ChildLine, Event, Invocation, Record, Stream, TaskId};

use super::recorded_task::RecordedTask;

#[derive(Default)]
struct Recording {
	started_map: HashMap<TaskId, (usize, Timestamp)>,
	task_list: Vec<RecordedTask>,
}

impl Recording {
	fn apply(&mut self, record: Record) {
		let (Some(id), at) = (record.task, record.at) else {
			return;
		};
		match record.event {
			Event::TaskStarted {
				invocation,
				command: _command,
				label: _label,
				transform: _transform,
			} => self.start(id, at, invocation),
			Event::TaskOutput { stream, line } => self.output(id, at, stream, line),
			Event::TaskPartial { stream, line } => self.partial(id, at, stream, line),
			Event::TaskFinished {
				duration_ms,
				exit,
				outcome: _outcome,
			} => self.finish(id, exit, Duration::from_millis(duration_ms)),
			Event::Debug {
				level: _level,
				message: _message,
				target: _target,
			} => {}
			Event::Error(_)
			| Event::Info(_)
			| Event::Resized(_)
			| Event::RunStarted(_)
			| Event::Tick
			| Event::Warn(_) => {}
			Event::TaskFact { fact: _fact } => {}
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
	}

	fn finish(&mut self, id: TaskId, exit: Option<ChildExit>, duration: Duration) {
		if let Some((task, _started)) = self.started_task(id) {
			task.finish(exit, duration);
		}
	}

	fn output(&mut self, id: TaskId, at: Timestamp, stream: Stream, line: ChildLine) {
		if let Some((task, started)) = self.started_task(id) {
			task.push_line(offset(started, at), stream, line);
		}
	}

	fn partial(&mut self, id: TaskId, at: Timestamp, stream: Stream, line: ChildLine) {
		if let Some((task, started)) = self.started_task(id) {
			task.push_partial(offset(started, at), stream, line);
		}
	}

	fn start(&mut self, id: TaskId, at: Timestamp, invocation: Option<Invocation>) {
		if let Some(recorded) = invocation {
			let _: Option<(usize, Timestamp)> =
				self.started_map.insert(id, (self.task_list.len(), at));
			self.task_list.push(RecordedTask::new(recorded));
		}
	}

	fn started_task(&mut self, id: TaskId) -> Option<(&mut RecordedTask, Timestamp)> {
		if let Some(&(index, started)) = self.started_map.get(&id)
			&& let Some(task) = self.task_list.get_mut(index)
		{
			Some((task, started))
		} else {
			None
		}
	}
}

fn offset(started: Timestamp, at: Timestamp) -> Duration {
	Duration::try_from(at.duration_since(started)).unwrap_or_default()
}

pub(super) fn recorded_task_list(record_list: Vec<Record>) -> Vec<RecordedTask> {
	let mut recording = Recording::default();
	for record in record_list {
		recording.apply(record);
	}
	recording.task_list
}
