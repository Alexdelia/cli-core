use std::ffi::OsString;

use proc::{LaunchEnd, LaunchStep, NoLaunchStep, OwnLauncher};
use ui::{OutputOption, Stdio, Theme, mode};

use crate::fail::fail;
use crate::{AppId, Environment, Exit};

#[must_use]
pub fn session_launcher(
	app: AppId,
	theme: &'static Theme,
	launcher: OwnLauncher,
	argument_list: &[OsString],
) -> Option<Exit> {
	session_launcher_after(app, theme, launcher, argument_list, NoLaunchStep)
}

#[must_use]
pub fn session_launcher_after<S>(
	app: AppId,
	theme: &'static Theme,
	launcher: OwnLauncher,
	argument_list: &[OsString],
	step: S,
) -> Option<Exit>
where
	S: LaunchStep,
{
	launcher
		.enter(argument_list)
		.map(|launch| launch_exit(app, theme, launch.become_command_after(step)))
}

fn launch_exit(app: AppId, theme: &'static Theme, launch_end: LaunchEnd) -> Exit {
	let exit = Exit::from(launch_end.end);
	launch_end.refusal.map_or(exit, |refusal| {
		let env = Environment::from_process(app);
		let mut stdio = Stdio::process(&env.ui);
		let mode = mode(&OutputOption::default(), stdio.terminal(), &env.ui, theme);
		fail(&mut stdio, mode, &refusal, exit)
	})
}
