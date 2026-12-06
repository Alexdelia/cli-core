use std::fs::File;
use std::os::fd::OwnedFd;

use super::failing_writer::FailingWriter;
use crate::ask::PromptDevice;

#[derive(Debug)]
pub(crate) struct FakePromptDevice {
	input: OwnedFd,
	output: OwnedFd,
	write_count_per_output: usize,
}

impl FakePromptDevice {
	pub(crate) fn new<I, O>(input: I, output: O, write_count_per_output: usize) -> Self
	where
		I: Into<OwnedFd>,
		O: Into<OwnedFd>,
	{
		Self {
			input: input.into(),
			output: output.into(),
			write_count_per_output,
		}
	}
}

impl PromptDevice for FakePromptDevice {
	type Input = File;
	type Output = FailingWriter<File>;

	fn input(&self) -> File {
		File::from(self.input.try_clone().unwrap())
	}

	fn output(&self) -> FailingWriter<File> {
		FailingWriter::recording(
			self.write_count_per_output,
			File::from(self.output.try_clone().unwrap()),
		)
	}
}
