use std::collections::VecDeque;
use std::time::Duration;

use ui::{ChildExit, ChildLine, Invocation, Stream};

use crate::runner::{ChildChunk, ChildEvent};

#[derive(Debug)]
pub(super) struct RecordedTask {
	argv: Vec<String>,
	chunk_list: Vec<(Duration, ChildChunk)>,
	cwd: String,
	duration: Duration,
	exit: Option<ChildExit>,
}

impl RecordedTask {
	pub(super) fn argv(&self) -> &[String] {
		&self.argv
	}

	pub(super) const fn finish(&mut self, exit: Option<ChildExit>, duration: Duration) {
		self.exit = exit;
		self.duration = duration;
	}

	pub(super) fn into_event_list(self) -> VecDeque<(Duration, ChildEvent)> {
		let mut event_list: VecDeque<(Duration, ChildEvent)> = self
			.chunk_list
			.into_iter()
			.map(|(offset, chunk)| (offset, ChildEvent::Chunk(chunk)))
			.collect();
		event_list.push_back((self.duration, ChildEvent::Exited(self.exit)));
		event_list
	}

	pub(super) fn matches(&self, argv: &[String], cwd: &str) -> bool {
		self.argv == argv && self.cwd == cwd
	}

	pub(super) fn new(invocation: Invocation) -> Self {
		Self {
			argv: invocation.argv,
			chunk_list: Vec::new(),
			cwd: invocation.cwd,
			duration: Duration::ZERO,
			exit: None,
		}
	}

	fn open_chunk(&mut self, offset: Duration, stream: Stream) -> Option<&mut ChildChunk> {
		let entry = self.chunk_list.last_mut()?;
		let open = entry.0 == offset && entry.1.stream == stream && entry.1.partial.is_none();
		open.then_some(&mut entry.1)
	}

	pub(super) fn push_line(&mut self, offset: Duration, stream: Stream, line: ChildLine) {
		match self.open_chunk(offset, stream) {
			Some(chunk) => chunk.line_list.push(line),
			None => self.chunk_list.push((
				offset,
				ChildChunk {
					stream,
					line_list: vec![line],
					partial: None,
				},
			)),
		}
	}

	pub(super) fn push_partial(&mut self, offset: Duration, stream: Stream, line: ChildLine) {
		match self.open_chunk(offset, stream) {
			Some(chunk) => chunk.partial = Some(line),
			None => self.chunk_list.push((
				offset,
				ChildChunk {
					stream,
					line_list: Vec::new(),
					partial: Some(line),
				},
			)),
		}
	}

	pub(super) const fn spawned(&self) -> bool {
		self.exit.is_some() || !self.chunk_list.is_empty()
	}
}
