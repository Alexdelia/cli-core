use std::io;
use std::os::fd::AsFd;

use rustix::termios::{OptionalActions, Termios, tcgetattr, tcsetattr};

pub(crate) struct SavedTermios<F: AsFd> {
	input: F,
	termios: Termios,
}

impl<F: AsFd> SavedTermios<F> {
	pub(crate) fn restore(&self) {
		let _unrestorable = tcsetattr(&self.input, OptionalActions::Now, &self.termios);
	}

	pub(crate) fn save(input: F) -> io::Result<Self> {
		tcgetattr(&input)
			.map(|termios| Self { input, termios })
			.map_err(io::Error::from)
	}
}
