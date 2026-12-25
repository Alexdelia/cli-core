use std::io;

use ui::{ChildLine, Stream};

use super::line_splitter::LineSplitter;
use crate::runner::{ChildChunk, ChildEvent};

pub(super) const PARTIAL_BYTE_LIMIT: usize = 4096;
pub(super) const READ_SIZE: usize = 64 * 1024;
const UTF8_CONTINUATION: u8 = 0b1000_0000;
const UTF8_CONTINUATION_MASK: u8 = 0b1100_0000;
const UTF8_MAX_CHAR_LEN: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decoding {
	Line,
	PassThrough,
	Quiet,
}

pub(super) struct OutputDecoder {
	buffer: Vec<u8>,
	decoding: Decoding,
	sent_partial: Vec<u8>,
	splitter: LineSplitter,
	stream: Stream,
}

pub(super) struct OutputRead {
	closed: bool,
	event_list: Vec<ChildEvent>,
}

impl OutputRead {
	pub(super) fn into_parts(self) -> (Vec<ChildEvent>, bool) {
		(self.event_list, self.closed)
	}
}

impl OutputDecoder {
	pub(super) fn buffer(&mut self) -> &mut [u8] {
		&mut self.buffer
	}

	fn bytes(&self, byte_list: &[u8]) -> ChildEvent {
		ChildEvent::Bytes {
			byte_list: byte_list.to_vec(),
			stream: self.stream,
		}
	}

	fn changed_partial(&mut self) -> Option<ChildLine> {
		let segment = whole_char_prefix(self.splitter.live_segment()?);
		(segment != self.sent_partial.as_slice()).then(|| {
			self.sent_partial.clear();
			self.sent_partial.extend_from_slice(segment);
			ChildLine::new(segment.to_vec())
		})
	}

	fn chunk(&self, line_list: Vec<ChildLine>, partial: Option<ChildLine>) -> Option<ChildEvent> {
		(!line_list.is_empty() || partial.is_some()).then_some(ChildEvent::Chunk(ChildChunk {
			stream: self.stream,
			line_list,
			partial,
		}))
	}

	fn close(&mut self, failure: Option<io::Error>) -> OutputRead {
		let unterminated = self.splitter.finish().into_iter().collect();
		let last = if self.decoding == Decoding::Quiet {
			Some(self.bytes(&[]))
		} else {
			self.chunk(unterminated, None)
		};
		let read_failure = failure.map(|error| ChildEvent::ReadFailed {
			stream: self.stream,
			message: error.to_string(),
		});
		OutputRead {
			closed: true,
			event_list: last.into_iter().chain(read_failure).collect(),
		}
	}

	pub(super) fn decode(&mut self, read: io::Result<usize>) -> OutputRead {
		match read {
			Ok(0) => self.close(None),
			Ok(count) => self.decode_filled(count),
			Err(error) => self.close(Some(error)),
		}
	}

	fn decode_filled(&mut self, count: usize) -> OutputRead {
		let filled = self.buffer.get(..count).unwrap_or_default();
		if self.decoding == Decoding::Quiet {
			return OutputRead {
				closed: false,
				event_list: vec![self.bytes(filled)],
			};
		}
		let raw =
			(self.decoding == Decoding::PassThrough).then(|| ChildEvent::Raw(filled.to_vec()));
		let line_list = self.splitter.push(filled);
		if !line_list.is_empty() {
			self.sent_partial.clear();
		}
		let partial = self.changed_partial();
		OutputRead {
			closed: false,
			event_list: raw
				.into_iter()
				.chain(self.chunk(line_list, partial))
				.collect(),
		}
	}

	pub(super) fn new(stream: Stream) -> Self {
		Self {
			buffer: vec![0; READ_SIZE],
			decoding: Decoding::Line,
			sent_partial: Vec::new(),
			splitter: LineSplitter::default(),
			stream,
		}
	}

	pub(super) const fn passing_through(mut self) -> Self {
		self.decoding = Decoding::PassThrough;
		self
	}

	pub(super) const fn quiet(mut self) -> Self {
		self.decoding = Decoding::Quiet;
		self
	}
}

fn whole_char_prefix(segment: &[u8]) -> &[u8] {
	let prefix = segment.get(..PARTIAL_BYTE_LIMIT).unwrap_or(segment);
	let tail_start = prefix.len().saturating_sub(UTF8_MAX_CHAR_LEN);
	let tail = prefix.get(tail_start..).unwrap_or_default();
	let held = tail
		.iter()
		.rposition(|byte| !continues_char(*byte))
		.and_then(|position| tail.get(position..))
		.unwrap_or_default();
	if held
		.first()
		.is_some_and(|lead| utf8_char_len(*lead) > held.len())
	{
		prefix
			.get(..prefix.len().saturating_sub(held.len()))
			.unwrap_or(prefix)
	} else {
		prefix
	}
}

const fn continues_char(byte: u8) -> bool {
	byte & UTF8_CONTINUATION_MASK == UTF8_CONTINUATION
}

const fn utf8_char_len(lead: u8) -> usize {
	match lead {
		0xC0..=0xDF => 2,
		0xE0..=0xEF => 3,
		0xF0..=0xF7 => 4,
		_ => 1,
	}
}
