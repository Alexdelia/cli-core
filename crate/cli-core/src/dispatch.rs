use std::ffi::OsString;

use app::{Context, Exit};
#[cfg(feature = "run-view")]
use replay::{View, show_run};
use ui::OutputOption;

use crate::{Command, Mount};

#[cfg(any(
	feature = "config",
	feature = "doctor",
	feature = "exec",
	feature = "run-view",
	feature = "shell"
))]
#[must_use]
pub fn dispatch(
	command: &Command,
	argument_list: &[OsString],
	option: OutputOption,
	mount: &Mount<'_>,
	context: Context<'_>,
) -> Exit {
	#[cfg(any(feature = "exec", feature = "run-view", feature = "shell"))]
	let owned = command.clone();
	#[cfg(not(any(feature = "exec", feature = "run-view", feature = "shell")))]
	let owned = *command;
	#[cfg(not(any(feature = "exec", feature = "doctor")))]
	let _: &[OsString] = argument_list;
	#[cfg(not(any(
		feature = "config",
		feature = "doctor",
		feature = "exec",
		feature = "run-view"
	)))]
	let _: OutputOption = option;
	#[cfg(not(any(feature = "config", feature = "doctor", feature = "shell")))]
	let _: &Mount<'_> = mount;
	match owned {
		#[cfg(feature = "config")]
		Command::Config(config_command) => {
			config::config_command(config_command, mount.config, option, context)
		}
		#[cfg(feature = "doctor")]
		Command::Doctor => doctor::doctor_command(mount.probe_list, argument_list, option, context),
		#[cfg(feature = "exec")]
		Command::Exec(target) => exec::exec(&target, argument_list, option, context),
		#[cfg(feature = "replay")]
		Command::Replay(selector) => show_run(View::Replay, &selector, option, context),
		#[cfg(feature = "run-view")]
		Command::Report(selector) => show_run(View::Report, &selector, option, context),
		#[cfg(feature = "shell")]
		Command::Shell(shell_command) => {
			completion::shell_command(shell_command, mount.shell_extra, context)
		}
	}
}

#[cfg(not(any(
	feature = "config",
	feature = "doctor",
	feature = "exec",
	feature = "run-view",
	feature = "shell"
)))]
#[must_use]
pub const fn dispatch(
	_command: &Command,
	_argument_list: &[OsString],
	_option: OutputOption,
	_mount: &Mount<'_>,
	_context: Context<'_>,
) -> Exit {
	Exit::Ok
}
