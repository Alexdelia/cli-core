use std::fmt::{self, Debug, Formatter};
use std::io;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

use rustix::process::getpgrp;
use rustix::termios::{isatty, tcgetpgrp};

pub struct TerminalInput {
	foreground: Box<dyn Fn() -> bool>,
	input: OwnedFd,
}

impl TerminalInput {
	fn adopt(
		input: io::Result<OwnedFd>,
		stdout_is_terminal: bool,
		claude_code: bool,
		foreground: Box<dyn Fn() -> bool>,
	) -> Option<Self> {
		input
			.ok()
			.filter(|owned| stdout_is_terminal && !claude_code && isatty(owned))
			.map(|owned| Self {
				foreground,
				input: owned,
			})
	}

	pub(super) fn in_foreground(&self) -> bool {
		(self.foreground)()
	}

	#[must_use]
	pub fn interactive(
		input: OwnedFd,
		stdout_is_terminal: bool,
		claude_code: bool,
		foreground: Box<dyn Fn() -> bool>,
	) -> Option<Self> {
		Self::adopt(Ok(input), stdout_is_terminal, claude_code, foreground)
	}

	#[must_use]
	pub fn process(stdout_is_terminal: bool, claude_code: bool) -> Option<Self> {
		let stdin_in_foreground: Box<dyn Fn() -> bool> = Box::new(|| foreground(io::stdin()));
		let shown = stdout_is_terminal && stdin_in_foreground();
		Self::adopt(
			io::stdin().as_fd().try_clone_to_owned(),
			shown,
			claude_code,
			stdin_in_foreground,
		)
	}
}

impl AsFd for TerminalInput {
	fn as_fd(&self) -> BorrowedFd<'_> {
		self.input.as_fd()
	}
}

impl Debug for TerminalInput {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("TerminalInput").finish_non_exhaustive()
	}
}

pub(super) fn foreground(input: impl AsFd) -> bool {
	tcgetpgrp(input) == Ok(getpgrp())
}
