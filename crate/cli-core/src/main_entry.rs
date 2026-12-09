use std::ffi::OsString;
use std::process::ExitCode;

use app::{AppId, Context, Exit, RunSettingSource};
use clap::Parser;
#[cfg(feature = "shell")]
use clap_complete::CompleteEnv;
use proc::UninheritedEnv;
use ui::{OutputOption, Theme};

use crate::augment;

pub fn main<C, D>(
	app: AppId,
	uninherited: UninheritedEnv,
	theme: &'static Theme,
	run_setting: &dyn RunSettingSource,
	dispatch: D,
) -> ExitCode
where
	C: Parser,
	D: FnOnce(C, &[OsString], OutputOption, Context<'_>) -> Exit,
{
	#[cfg(feature = "shell")]
	CompleteEnv::with_factory(|| app::command::<C>(app, augment)).complete();
	app::main::<C, D>(app, uninherited, theme, run_setting, augment, dispatch)
}
