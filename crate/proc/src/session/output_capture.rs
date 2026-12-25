use ui::{Stream, TaskId, TaskOutcome};

use super::finished::{End, Finished};
use super::quiet_capture::QuietCapture;
use crate::Program;
use crate::runner::ChildChunk;

pub(super) struct OutputCapture {
	hidden: bool,
	quiet: Option<QuietCapture>,
	stderr_byte_list: Option<Vec<u8>>,
	stdout_byte_list: Option<Vec<u8>>,
}

impl OutputCapture {
	pub(super) fn finished(self, id: TaskId, outcome: TaskOutcome, end: End) -> Finished {
		let (stdout, stderr) = match self.quiet {
			Some(quiet) => quiet.into_stdout_and_stderr(),
			None => (
				self.stdout_byte_list.unwrap_or_default(),
				self.stderr_byte_list.unwrap_or_default(),
			),
		};
		Finished {
			end,
			id,
			outcome,
			stderr,
			stdout,
		}
	}

	pub(super) const fn is_quiet(&self) -> bool {
		self.quiet.is_some()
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
			byte_list.extend(chunk.terminated_byte_list());
		}
	}

	pub(super) fn of(program: &Program) -> Self {
		Self {
			hidden: program.hides_stdout(),
			quiet: program.quiet_limit().map(QuietCapture::new),
			stderr_byte_list: program.captures_stderr_apart().then(Vec::new),
			stdout_byte_list: program.captures_stdout().then(Vec::new),
		}
	}

	pub(super) const fn quiet(&mut self) -> Option<&mut QuietCapture> {
		self.quiet.as_mut()
	}
}
