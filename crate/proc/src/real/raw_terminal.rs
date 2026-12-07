use std::io;
use std::os::fd::BorrowedFd;

use rustix::termios::{OptionalActions, Termios, tcgetattr, tcsetattr};

pub(crate) struct RawTerminal<'input> {
	cooked: Termios,
	input: BorrowedFd<'input>,
}

impl<'input> RawTerminal<'input> {
	pub(crate) fn enter(input: BorrowedFd<'input>) -> io::Result<Self> {
		tcgetattr(input)
			.and_then(|cooked| {
				let mut raw = cooked.clone();
				raw.make_raw();
				tcsetattr(input, OptionalActions::Now, &raw).map(|()| Self { cooked, input })
			})
			.map_err(io::Error::from)
	}
}

impl Drop for RawTerminal<'_> {
	fn drop(&mut self) {
		let _: Option<()> = tcsetattr(self.input, OptionalActions::Now, &self.cooked).ok();
	}
}
