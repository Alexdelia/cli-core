use std::ffi::OsString;
use std::io;

use ui::Prose;

pub trait LaunchStep {
	fn before_command(&mut self, word_list: &[OsString]) -> Result<(), Prose>;

	fn command_not_started(&mut self, _error: &io::Error) {}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoLaunchStep;

impl LaunchStep for NoLaunchStep {
	fn before_command(&mut self, _word_list: &[OsString]) -> Result<(), Prose> {
		Ok(())
	}
}
