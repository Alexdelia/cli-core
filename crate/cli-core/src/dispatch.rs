use std::ffi::OsString;

use app::{Context, Exit};
use ui::OutputOption;

use crate::Command;

#[must_use]
pub fn dispatch(
	command: &Command,
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	match command.clone() {
		#[cfg(feature = "exec")]
		Command::Exec(target) => exec::exec(&target, argument_list, option, context),
	}
}
