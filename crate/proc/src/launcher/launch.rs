use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::process::CommandExt as _;

use rustix::process::{ioctl_tiocsctty, setsid};
use tokio::process::Command;
use ui::{Prose, prose, resource};

use super::launch_end::LaunchEnd;
use super::launch_step::LaunchStep;
use super::launch_word::{read_word_list, without_option};

pub(super) const CONTROLLING_TERMINAL: &str = "--ctty";
pub(super) const END_OF_OPTION_LIST: &str = "--";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
	argv: Vec<OsString>,
	takes_terminal: bool,
	word_list: Vec<OsString>,
}

impl Launch {
	#[must_use]
	pub fn become_command_after<S>(self, mut step: S) -> LaunchEnd
	where
		S: LaunchStep,
	{
		self.argv
			.split_first()
			.map_or_else(LaunchEnd::answered, |(executable, argument_list)| {
				start_session()
					.and_then(|()| take_terminal(self.takes_terminal))
					.and_then(|()| step.before_command(&self.word_list))
					.map_or_else(LaunchEnd::refused, |()| {
						let error = become_program(executable, argument_list);
						step.command_not_started(&error);
						LaunchEnd::not_run(executable, error)
					})
			})
	}

	pub(super) fn told(told_list: &[OsString]) -> Self {
		let (word_list, after_word_list) = read_word_list(told_list);
		let after_terminal = without_option(after_word_list, CONTROLLING_TERMINAL);
		let command = after_terminal.unwrap_or(after_word_list);
		Self {
			argv: without_option(command, END_OF_OPTION_LIST)
				.unwrap_or(command)
				.to_vec(),
			takes_terminal: after_terminal.is_some(),
			word_list,
		}
	}
}

fn become_program(executable: &OsStr, argument_list: &[OsString]) -> io::Error {
	Command::new(executable)
		.args(argument_list)
		.as_std_mut()
		.exec()
}

fn start_session() -> Result<(), Prose> {
	setsid().map(|_| ()).map_err(|errno| {
		prose!(
			"cannot start a session: {}",
			resource::io_error(&errno.into())
		)
	})
}

fn take_terminal(is_wanted: bool) -> Result<(), Prose> {
	if !is_wanted {
		return Ok(());
	}
	ioctl_tiocsctty(io::stdin()).map_err(|errno| {
		prose!(
			"cannot take the terminal: {}",
			resource::io_error(&errno.into())
		)
	})
}
