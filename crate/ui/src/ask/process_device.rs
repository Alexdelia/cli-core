use std::io::{self, Stderr, Stdin};

use super::prompt_device::PromptDevice;

pub(crate) struct ProcessDevice;

impl PromptDevice for ProcessDevice {
	type Input = Stdin;
	type Output = Stderr;

	fn input(&self) -> Stdin {
		io::stdin()
	}

	fn output(&self) -> Stderr {
		io::stderr()
	}
}
