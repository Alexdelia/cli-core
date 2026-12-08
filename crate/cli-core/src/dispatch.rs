use std::ffi::OsString;

use app::{Context, Exit};
use ui::OutputOption;

use crate::{Command, Mount};

#[must_use]
pub fn dispatch(
	command: &Command,
	argument_list: &[OsString],
	option: OutputOption,
	mount: &Mount<'_>,
	context: Context<'_>,
) -> Exit {
	#[cfg(feature = "exec")]
	let owned = command.clone();
	#[cfg(not(feature = "exec"))]
	let owned = *command;
	#[cfg(not(feature = "exec"))]
	let _: &[OsString] = argument_list;
	#[cfg(not(feature = "config"))]
	let _: &Mount<'_> = mount;
	match owned {
		#[cfg(feature = "config")]
		Command::Config(config_command) => {
			config::config_command(config_command, mount.config, option, context)
		}
		#[cfg(feature = "exec")]
		Command::Exec(target) => exec::exec(&target, argument_list, option, context),
	}
}
