use ui::Stream;

use crate::Program;
use crate::runner::ChildChunk;

pub(super) struct StdoutCapture {
	byte_list: Option<Vec<u8>>,
	hidden: bool,
	merges_stderr: bool,
}

impl StdoutCapture {
	pub(super) fn into_bytes(self) -> Vec<u8> {
		self.byte_list.unwrap_or_default()
	}

	pub(super) fn journals(&self, chunk: &ChildChunk) -> bool {
		!(self.hidden && chunk.stream == Stream::Stdout)
	}

	pub(super) fn keep(&mut self, chunk: &ChildChunk) {
		if let Some(byte_list) = self
			.byte_list
			.as_mut()
			.filter(|_| chunk.stream == Stream::Stdout || self.merges_stderr)
		{
			for line in &chunk.line_list {
				byte_list.extend_from_slice(line.as_bytes());
				byte_list.push(b'\n');
			}
		}
	}

	pub(super) fn of(program: &Program) -> Self {
		Self {
			byte_list: program.captures_stdout().then(Vec::new),
			hidden: program.hides_stdout(),
			merges_stderr: program.captures_stderr(),
		}
	}
}
