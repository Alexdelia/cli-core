use std::io;
use std::path::Path;

use ui::resource::{io_error, path};
use ui::{Mode, Notice, Stdio, prose};

use crate::Exit;
use crate::fail::fail_with_help;

#[derive(Debug)]
pub struct Refusal {
	exit: Exit,
	notice: Notice,
}

impl Refusal {
	#[must_use]
	pub const fn exit(&self) -> Exit {
		self.exit
	}

	#[must_use]
	pub const fn new(notice: Notice, exit: Exit) -> Self {
		Self { exit, notice }
	}

	#[must_use]
	pub const fn notice(&self) -> &Notice {
		&self.notice
	}

	pub fn reported(&self, stdio: &mut Stdio, mode: Mode) -> Exit {
		fail_with_help(stdio, mode, &self.notice, self.exit)
	}

	#[must_use]
	pub fn unreadable(file: &Path, error: &io::Error) -> Self {
		Self::new(
			Notice::from(prose!(
				"cannot read {}: {}",
				path::file(file),
				io_error(error)
			)),
			Exit::IoError,
		)
	}
}
