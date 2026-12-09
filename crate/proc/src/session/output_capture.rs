use ui::{Stream, TaskId, TaskOutcome};

use super::finished::{End, Finished};
use crate::Program;
use crate::runner::ChildChunk;

pub(super) struct OutputCapture {
	hidden: bool,
	stderr_byte_list: Option<Vec<u8>>,
	stdout_byte_list: Option<Vec<u8>>,
}

impl OutputCapture {
	fn append(byte_list: &mut Vec<u8>, chunk: &ChildChunk) {
		for line in &chunk.line_list {
			byte_list.extend_from_slice(line.as_bytes());
			byte_list.push(b'\n');
		}
	}

	pub(super) fn finished(self, id: TaskId, outcome: TaskOutcome, end: End) -> Finished {
		Finished {
			end,
			id,
			outcome,
			stderr: self.stderr_byte_list.unwrap_or_default(),
			stdout: self.stdout_byte_list.unwrap_or_default(),
		}
	}

	pub(super) fn journals(&self, chunk: &ChildChunk) -> bool {
		!(self.hidden && chunk.stream == Stream::Stdout)
	}

	pub(super) fn keep(&mut self, chunk: &ChildChunk) {
		let kept = match chunk.stream {
			Stream::Stderr => self.stderr_byte_list.as_mut(),
			Stream::Stdout => self.stdout_byte_list.as_mut(),
		};
		if let Some(byte_list) = kept {
			Self::append(byte_list, chunk);
		}
	}

	pub(super) fn of(program: &Program) -> Self {
		Self {
			hidden: program.hides_stdout(),
			stderr_byte_list: program.captures_stderr_apart().then(Vec::new),
			stdout_byte_list: program.captures_stdout().then(Vec::new),
		}
	}
}
