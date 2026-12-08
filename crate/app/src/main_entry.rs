use std::env::{args_os, current_exe};
use std::ffi::OsString;
use std::io;
use std::process::ExitCode;

use clap::Parser;
use clock::SystemClock;
use proc::{
	Launched, PreSessionBuffer, ProcessSignal, Program, Real, SpawnError, UninheritedEnv, detach,
	terminate_pid,
};
use tokio::runtime::{Builder, Runtime};
use tracing::subscriber::set_global_default;
use ui::{OutputOption, Stdio, Theme};

use crate::{AppId, Augment, Context, DefaultRunSetting, Environment, Exit, RunSettingSource, run};

pub fn main<C, D>(
	app: AppId,
	uninherited: UninheritedEnv,
	theme: &'static Theme,
	augment: Augment,
	dispatch: D,
) -> ExitCode
where
	C: Parser,
	D: FnOnce(C, &[OsString], OutputOption, Context<'_>) -> Exit,
{
	main_with::<C, D>(
		app,
		uninherited,
		theme,
		&DefaultRunSetting,
		augment,
		dispatch,
	)
}

pub fn main_with<C, D>(
	app: AppId,
	uninherited: UninheritedEnv,
	theme: &'static Theme,
	run_setting: &dyn RunSettingSource,
	augment: Augment,
	dispatch: D,
) -> ExitCode
where
	C: Parser,
	D: FnOnce(C, &[OsString], OutputOption, Context<'_>) -> Exit,
{
	let argument_list: Vec<OsString> = args_os().collect();
	let env = Environment::from_process(app);
	let mut stdio = Stdio::process(&env.ui);
	let pre_session = PreSessionBuffer::default();
	let _installed = set_global_default(pre_session.subscriber(env.log_filter.target_filter()));
	let context = Context {
		binary: current_exe,
		clock: SystemClock::start,
		detach: &detacher(uninherited),
		env: &env,
		pre_session: &pre_session,
		run_setting,
		runner: &Real::new(uninherited),
		runtime,
		signal_source: &ProcessSignal,
		stdio: &mut stdio,
		terminate: &terminate_pid,
		theme,
	};
	let exit = run::<C, D>(&argument_list, context, augment, dispatch);
	drop(stdio);
	ExitCode::from(exit)
}

fn runtime() -> io::Result<Runtime> {
	Builder::new_current_thread().enable_all().build()
}

pub(crate) fn detacher(
	uninherited: UninheritedEnv,
) -> impl Fn(&Program) -> Result<Launched, SpawnError> {
	move |program| detach(program, uninherited)
}
