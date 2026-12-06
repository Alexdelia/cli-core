use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use super::buffer_capacity::BUFFER_CAPACITY;
use super::event_file_error::EventFileError;
use super::schema_check::check_schema;
use crate::event::{Record, decode};

#[derive(Debug)]
pub struct EventTail {
	consumed: usize,
	line: u64,
	pending: Vec<u8>,
	reader: BufReader<File>,
}

impl EventTail {
	pub(super) const fn consumed(&self) -> usize {
		self.consumed
	}

	pub(super) const fn finish(&self) -> Result<(), EventFileError> {
		if self.line == 0 {
			Err(EventFileError::Decode { line: 1 })
		} else {
			Ok(())
		}
	}

	pub fn next_record(&mut self) -> Result<Option<Record>, EventFileError> {
		let _read_byte_count = self
			.reader
			.read_until(b'\n', &mut self.pending)
			.map_err(EventFileError::Read)?;
		let Some(complete) = self.pending.strip_suffix(b"\n") else {
			return Ok(None);
		};
		self.line = self.line.saturating_add(1);
		self.consumed = self.consumed.saturating_add(self.pending.len());
		let decoded = decoded(complete, self.line);
		self.pending.clear();
		decoded.map(Some)
	}

	pub fn open(event_file: &Path) -> Result<Self, EventFileError> {
		File::open(event_file)
			.map(|file| Self {
				consumed: 0,
				line: 0,
				pending: Vec::new(),
				reader: BufReader::with_capacity(BUFFER_CAPACITY, file),
			})
			.map_err(EventFileError::Read)
	}
}

fn decoded(complete: &[u8], line: u64) -> Result<Record, EventFileError> {
	let text = str::from_utf8(complete)
		.ok()
		.ok_or(EventFileError::Decode { line })?;
	if line == 1 {
		check_schema(Some(text))?;
	}
	decode(text).ok().ok_or(EventFileError::Decode { line })
}
