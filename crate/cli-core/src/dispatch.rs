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
	#[cfg(any(feature = "exec", feature = "shell"))]
	let owned = command.clone();
	#[cfg(not(any(feature = "exec", feature = "shell")))]
	let owned = *command;
	#[cfg(not(any(feature = "exec", feature = "doctor")))]
	let _: &[OsString] = argument_list;
	#[cfg(not(any(feature = "config", feature = "doctor", feature = "exec")))]
	let _: OutputOption = option;
	#[cfg(not(any(feature = "config", feature = "doctor", feature = "shell")))]
	let _: &Mount<'_> = mount;
	match owned {
		#[cfg(feature = "config")]
		Command::Config(config_command) => {
			config::config_command(config_command, mount.config, option, context)
		}
		#[cfg(feature = "doctor")]
		Command::Doctor => doctor::doctor(mount.probe_list, argument_list, option, context),
		#[cfg(feature = "exec")]
		Command::Exec(target) => exec::exec(&target, argument_list, option, context),
		#[cfg(feature = "shell")]
		Command::Shell(shell_command) => {
			completion::shell_command(shell_command, mount.shell_extra, context)
		}
	}
}
