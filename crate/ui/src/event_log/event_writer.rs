use std::io::{self, BufWriter, Write};

use jiff::Timestamp;

use super::buffer_capacity::BUFFER_CAPACITY;
use super::log_error::LogError;
use crate::event::{Event, Record, TaskId, encode_line_into};

pub(super) struct EventWriter {
	broken: Option<io::ErrorKind>,
	line: Vec<u8>,
	seq: u64,
	writer: BufWriter<Box<dyn Write + Send>>,
}

impl EventWriter {
	pub(super) fn append(
		&mut self,
		task: Option<TaskId>,
		at: Timestamp,
		event: Event,
	) -> Result<Record, LogError> {
		self.unbroken()?;
		let record = Record {
			at,
			event,
			seq: self.seq,
			task,
		};
		self.line.clear();
		encode_line_into(&record, &mut self.line);
		self.writer
			.write_all(&self.line)
			.map_err(|error| self.latch(error))?;
		self.seq = self.seq.saturating_add(1);
		Ok(record)
	}

	pub(super) fn flush(&mut self) -> Result<(), LogError> {
		self.unbroken()?;
		self.writer.flush().map_err(|error| self.latch(error))
	}

	pub(super) const fn is_broken(&self) -> bool {
		self.broken.is_some()
	}

	fn latch(&mut self, error: io::Error) -> LogError {
		self.broken = Some(error.kind());
		LogError::append(error)
	}

	pub(super) fn new(writer: Box<dyn Write + Send>) -> Self {
		Self {
			broken: None,
			line: Vec::new(),
			seq: 0,
			writer: BufWriter::with_capacity(BUFFER_CAPACITY, writer),
		}
	}

	fn unbroken(&self) -> Result<(), LogError> {
		self.broken
			.map_or(Ok(()), |kind| Err(LogError::append(kind.into())))
	}
}
