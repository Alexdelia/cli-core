use std::fmt::{self, Debug, Formatter};
use std::time::Duration;

use clock::Clock;
use ui::resource::Command;
use ui::{ChildLine, Label, Prose, Stream, TaskEnd, TaskId, TaskOutcome, TaskStart};

use super::hold::Hold;
use super::output_silence::OutputSilence;
use super::session_handle::Session;
use crate::error::ProcError;
use crate::journal::{Journal, QueuePermit};
use crate::real::line_splitter::LineSplitter;
use crate::runner::{ChildChunk, LocalFuture};

const PIECE_SIZE: usize = 64 * 1024;

#[must_use]
pub struct TaskHandle<'session> {
	_running: Hold<'session>,
	clock: &'session dyn Clock,
	id: TaskId,
	journal: &'session Journal,
	silence: &'session OutputSilence,
	started: Duration,
}

impl Debug for TaskHandle<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("TaskHandle")
			.field("id", &self.id)
			.finish_non_exhaustive()
	}
}

impl<'session> TaskHandle<'session> {
	#[must_use]
	pub fn finish(self, outcome: TaskOutcome) -> TaskId {
		let end = TaskEnd {
			outcome,
			duration: self.clock.elapsed().saturating_sub(self.started),
			exit: None,
		};
		self.silence.forget(self.id);
		self.journal.finish_task(self.clock.now(), self.id, end);
		self.id
	}

	#[must_use]
	pub fn finish_known(self, fact: Prose) -> TaskId {
		self.journal.fact(self.clock.now(), self.id, fact);
		self.finish(TaskOutcome::Passed)
	}

	#[must_use]
	pub const fn id(&self) -> TaskId {
		self.id
	}

	pub fn output(&self, stream: Stream, text: &str) {
		let mut splitter = LineSplitter::default();
		let mut line_list = splitter.push(text.as_bytes());
		line_list.extend(splitter.finish());
		if let Some(chunk) = line_chunk(stream, line_list) {
			let permit = self.journal.reserve_chunk_now(&chunk);
			self.send(chunk, permit);
		}
	}

	pub fn output_paced<'text>(
		&'text self,
		stream: Stream,
		text: &'text str,
	) -> LocalFuture<'text, ()> {
		Box::pin(async move {
			let mut splitter = LineSplitter::default();
			for piece in text.as_bytes().chunks(PIECE_SIZE) {
				self.send_paced(stream, splitter.push(piece)).await;
			}
			self.send_paced(stream, splitter.finish().into_iter().collect())
				.await;
		})
	}

	fn send(&self, chunk: ChildChunk, permit: QueuePermit) {
		self.journal
			.output(self.clock.now(), self.id, chunk, permit);
		self.silence.restart(self.id, self.clock.elapsed());
	}

	fn send_paced(&self, stream: Stream, line_list: Vec<ChildLine>) -> LocalFuture<'_, ()> {
		Box::pin(async move {
			if let Some(chunk) = line_chunk(stream, line_list) {
				let permit = self.journal.reserve_chunk(&chunk).await;
				self.send(chunk, permit);
			}
		})
	}

	pub(super) fn start(
		session: &'session Session<'_>,
		label: Label,
		command: Option<Command>,
	) -> Result<Self, ProcError> {
		let start = TaskStart {
			label,
			command,
			invocation: None,
		};
		let clock = session.clock();
		let journal = session.journal();
		journal.start(clock.now(), start).map(|id| Self {
			journal,
			clock,
			id,
			silence: session.output_silence(),
			started: clock.elapsed(),
			_running: session.running().enter(),
		})
	}
}

fn line_chunk(stream: Stream, line_list: Vec<ChildLine>) -> Option<ChildChunk> {
	(!line_list.is_empty()).then_some(ChildChunk {
		line_list,
		partial: None,
		stream,
	})
}
