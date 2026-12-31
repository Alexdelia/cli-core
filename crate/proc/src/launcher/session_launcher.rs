use std::ffi::OsString;
use std::path::{Path, PathBuf};

use super::launch::{CONTROLLING_TERMINAL, END_OF_OPTION_LIST};
use super::launch_word::told_word_list;
use super::own_launcher::OwnLauncher;
use crate::program::Program;

const OWN_EXECUTABLE: &str = "/proc/self/exe";
pub(super) const WAIT: &str = "--wait";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SessionLauncher {
	executable: PathBuf,
	own_word_list: Option<&'static [&'static str]>,
}

impl SessionLauncher {
	pub(crate) fn argument_list(&self, program: &Program, on_terminal: bool) -> Vec<OsString> {
		let terminal = on_terminal.then_some(CONTROLLING_TERMINAL);
		let told_list: Vec<OsString> = self.own_word_list.map_or_else(
			|| {
				terminal
					.into_iter()
					.chain([WAIT])
					.map(OsString::from)
					.collect()
			},
			|own_list| {
				own_list
					.iter()
					.map(OsString::from)
					.chain(told_word_list(program.launch_word_list()))
					.chain(terminal.map(OsString::from))
					.collect()
			},
		);
		told_list
			.into_iter()
			.chain([OsString::from(END_OF_OPTION_LIST)])
			.chain(program.argv().iter().cloned())
			.collect()
	}

	pub(crate) fn executable(&self) -> &Path {
		&self.executable
	}

	pub(super) fn own(launcher: OwnLauncher) -> Self {
		Self {
			executable: PathBuf::from(OWN_EXECUTABLE),
			own_word_list: Some(launcher.word_list()),
		}
	}

	pub(super) const fn own_word_list(&self) -> Option<&'static [&'static str]> {
		self.own_word_list
	}

	pub(crate) const fn setsid(executable: PathBuf) -> Self {
		Self {
			executable,
			own_word_list: None,
		}
	}
}
