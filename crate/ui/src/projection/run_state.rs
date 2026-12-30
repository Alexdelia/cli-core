use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use jiff::Timestamp;

use super::TaskState;
use super::failure_tail::FailureTail;
use super::log_name_book::LogNameBook;
use crate::event::{
	ChildLine, Event, Record, Stream, TaskId, TaskOutcome, TerminalSize, TransformId,
};
use crate::prose::Prose;
use crate::resource::{Command, Label};
use crate::styled_line::StyledLine;

#[derive(Clone, Debug)]
pub struct RunState {
	failed_count: u64,
	just_finished: Option<TaskId>,
	latest_at: Timestamp,
	log_name_book: LogNameBook,
	run_dir: PathBuf,
	running_list: Vec<TaskId>,
	size: Option<TerminalSize>,
	task_map: HashMap<TaskId, TaskState>,
}

impl RunState {
	#[must_use]
	pub fn elapsed(&self, id: TaskId) -> Duration {
		self.task(id)
			.and_then(|task| {
				Duration::try_from(self.latest_at.duration_since(task.started_at())).ok()
			})
			.unwrap_or_default()
	}

	#[must_use]
	pub const fn failed_count(&self) -> u64 {
		self.failed_count
	}

	pub(crate) fn failure_tail(&self, id: TaskId) -> FailureTail {
		self.task(id)
			.map_or_else(FailureTail::default, TaskState::failure_tail)
	}

	fn finish(&mut self, id: TaskId, outcome: TaskOutcome) {
		self.running_list.retain(|&running| running != id);
		if let Some(task) = self.task_map.get_mut(&id) {
			task.finish();
			self.failed_count = self
				.failed_count
				.saturating_add(u64::from(outcome == TaskOutcome::Failed));
		}
		self.just_finished = Some(id);
	}

	fn free_finished_ring(&mut self) {
		if let Some(task) = self
			.just_finished
			.take()
			.and_then(|id| self.task_map.get_mut(&id))
		{
			task.forget_recent();
		}
	}

	fn hold(&mut self, id: TaskId, event: &Event) {
		if self.running_list.contains(&id)
			&& let Some(task) = self.task_map.get_mut(&id)
		{
			task.hold(event);
		}
	}

	pub(crate) fn holds(&self, record: &Record) -> bool {
		record
			.task
			.filter(|id| self.running_list.contains(id))
			.and_then(|id| self.task(id))
			.is_some_and(|task| task.holds(&record.event))
	}

	fn know(&mut self, id: TaskId, fact: Prose) {
		let () = self
			.task_map
			.get_mut(&id)
			.map_or((), |task| task.know(fact));
	}

	#[must_use]
	pub fn log_path(&self, id: TaskId) -> Option<&Path> {
		self.task(id).and_then(TaskState::kept_log_path)
	}

	#[must_use]
	pub fn logged_path(&self, label: &Label) -> Option<&Path> {
		let (_, first) = self
			.task_map
			.iter()
			.filter(|&(_, task)| task.label() == label && task.line_count() > 0)
			.min_by_key(|&(id, _)| id.0)?;
		first.kept_log_path()
	}

	pub(super) fn lose_log(&mut self, id: TaskId) {
		let () = self.task_map.get_mut(&id).map_or((), TaskState::lose_log);
	}

	#[must_use]
	pub fn new(run_dir: PathBuf) -> Self {
		Self {
			failed_count: 0,
			just_finished: None,
			latest_at: Timestamp::UNIX_EPOCH,
			log_name_book: LogNameBook::new(),
			run_dir,
			running_list: Vec::new(),
			size: None,
			task_map: HashMap::new(),
		}
	}

	pub fn observe(&mut self, record: &Record) -> Option<StyledLine> {
		self.free_finished_ring();
		self.latest_at = record.at;
		match (record.event.clone(), record.task) {
			(Event::RunStarted(header), _) => self.size = header.size,
			(Event::Resized(size), _) => self.size = Some(size),
			(Event::TaskFact { fact }, Some(id)) => self.know(id, fact),
			(
				Event::TaskFinished {
					duration_ms: _duration_ms,
					exit: _exit,
					outcome,
				},
				Some(id),
			) => self.finish(id, outcome),
			(
				Event::TaskStarted {
					command,
					invocation: _invocation,
					label,
					transform,
				},
				Some(id),
			) => self.start(id, label, command, transform, record.at),
			(Event::TaskOutput { line, stream }, Some(id)) => {
				return self.output(id, stream, &line);
			}
			(Event::TaskPartial { line, stream }, Some(id)) => self.partial(id, stream, &line),
			(Event::Error(_) | Event::Warn(_) | Event::Info(_), Some(id)) => {
				self.hold(id, &record.event);
			}
			_ => {}
		}
		None
	}

	fn output(&mut self, id: TaskId, stream: Stream, line: &ChildLine) -> Option<StyledLine> {
		self.task_map.get_mut(&id)?.output(stream, line)
	}

	fn partial(&mut self, id: TaskId, stream: Stream, line: &ChildLine) {
		let shown_now = self.shows_partial(id);
		if let Some(task) = self.task_map.get_mut(&id) {
			task.partial(stream, line, shown_now);
		}
	}

	#[must_use]
	pub fn partial_list(&self, id: TaskId) -> Vec<&StyledLine> {
		self.task(id)
			.filter(|_| self.size.is_some())
			.map_or_else(Vec::new, TaskState::partial_list)
	}

	pub(crate) fn reserve_log_name(&mut self, label: &Label) {
		let _log_name = self.log_name_book.free(label);
	}

	#[must_use]
	pub fn running_list(&self) -> &[TaskId] {
		&self.running_list
	}

	pub(crate) const fn set_size(&mut self, size: Option<TerminalSize>) {
		self.size = size;
	}

	pub(crate) fn shows_partial(&self, id: TaskId) -> bool {
		self.size.is_some() && self.running_list.contains(&id)
	}

	#[must_use]
	pub const fn size(&self) -> Option<TerminalSize> {
		self.size
	}

	fn start(
		&mut self,
		id: TaskId,
		label: Label,
		command: Option<Command>,
		transform: Vec<TransformId>,
		started_at: Timestamp,
	) {
		let log_path = self.run_dir.join(self.log_name_book.free(&label));
		self.running_list.push(id);
		let _replaced = self.task_map.insert(
			id,
			TaskState::new(label, command, started_at, log_path, transform),
		);
	}

	#[must_use]
	pub fn tail(&self, id: TaskId) -> Vec<&StyledLine> {
		self.task(id)
			.zip(self.window_height())
			.map_or_else(Vec::new, |(task, height)| task.tail(height))
	}

	#[must_use]
	pub fn task(&self, id: TaskId) -> Option<&TaskState> {
		self.task_map.get(&id)
	}

	#[must_use]
	pub fn window_height(&self) -> Option<usize> {
		self.size
			.map(|size| usize::from(size.rows).saturating_sub(1))
	}

	#[must_use]
	pub fn written_log_path(&self, id: TaskId) -> Option<&Path> {
		self.task(id)
			.filter(|task| task.line_count() > 0)
			.and_then(TaskState::kept_log_path)
	}
}
