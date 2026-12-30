use std::io::{self, Write};

use jiff::Timestamp;

use super::fused_writer::FusedWriter;
use crate::event::{Event, Record, TaskId, encode_line_into};

pub(super) struct EventWriter {
	failure: Option<io::Error>,
	line: Vec<u8>,
	seq: u64,
	writer: FusedWriter<Box<dyn Write + Send>>,
}

impl EventWriter {
	pub(super) fn append(&mut self, task: Option<TaskId>, at: Timestamp, event: Event) -> Record {
		let record = Record {
			at,
			event,
			seq: self.seq,
			task,
		};
		self.line.clear();
		encode_line_into(&record, &mut self.line);
		let written = self.writer.write(&self.line);
		self.keep(written);
		self.seq = self.seq.saturating_add(1);
		record
	}

	const fn around(writer: FusedWriter<Box<dyn Write + Send>>) -> Self {
		Self {
			failure: None,
			line: Vec::new(),
			seq: 0,
			writer,
		}
	}

	pub(super) fn flush(&mut self) {
		let flushed = self.writer.flush();
		self.keep(flushed);
	}

	pub(super) const fn is_lost(&self) -> bool {
		self.writer.is_blown()
	}

	fn keep(&mut self, result: io::Result<()>) {
		if let Err(error) = result {
			self.failure = Some(error);
		}
	}

	pub(super) const fn lost() -> Self {
		Self::around(FusedWriter::blown())
	}

	pub(super) fn new(writer: Box<dyn Write + Send>) -> Self {
		Self::around(FusedWriter::new(writer))
	}

	pub(super) const fn take_failure(&mut self) -> Option<io::Error> {
		self.failure.take()
	}
}
