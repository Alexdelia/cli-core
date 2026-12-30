use std::ffi::{OsStr, OsString};
use std::io;
use std::os::unix::process::CommandExt as _;

use rustix::process::{ioctl_tiocsctty, setsid};
use tokio::process::Command;
use ui::{Prose, prose, resource};

use super::launch_end::LaunchEnd;

pub(super) const CONTROLLING_TERMINAL: &str = "--ctty";
pub(super) const END_OF_OPTION_LIST: &str = "--";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
	argv: Vec<OsString>,
	takes_terminal: bool,
}

impl Launch {
	#[must_use]
	pub fn become_command_after<S>(self, step: S) -> LaunchEnd
	where
		S: FnOnce() -> Result<(), Prose>,
	{
		self.argv
			.split_first()
			.map_or_else(LaunchEnd::answered, |(executable, argument_list)| {
				start_session()
					.and_then(|()| take_terminal(self.takes_terminal))
					.and_then(|()| step())
					.map_or_else(LaunchEnd::refused, |()| {
						become_program(executable, argument_list)
					})
			})
	}

	pub(super) fn told(told_list: &[OsString]) -> Self {
		let after_terminal = after(told_list, CONTROLLING_TERMINAL);
		let command = after_terminal.unwrap_or(told_list);
		Self {
			argv: after(command, END_OF_OPTION_LIST)
				.unwrap_or(command)
				.to_vec(),
			takes_terminal: after_terminal.is_some(),
		}
	}
}

fn after<'list>(told_list: &'list [OsString], option: &str) -> Option<&'list [OsString]> {
	told_list
		.split_first()
		.filter(|told| told.0 == option)
		.map(|(_, rest)| rest)
}

fn become_program(executable: &OsStr, argument_list: &[OsString]) -> LaunchEnd {
	let error = Command::new(executable)
		.args(argument_list)
		.as_std_mut()
		.exec();
	LaunchEnd::not_run(executable, error)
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
