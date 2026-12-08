mod cli;
mod dispatch;
mod hello;

use std::process::ExitCode;

use app::AppId;
use cli_core::proc::UninheritedEnv;

use crate::cli::Cli;
use crate::dispatch::dispatch;

const APP: AppId = AppId {
	about: "demo app mounting the cli-core commands",
	env_prefix: "DEMO",
	name: "demo",
	scope: None,
	version: env!("CARGO_PKG_VERSION"),
};

fn main() -> ExitCode {
	app::main::<Cli, _>(
		APP,
		UninheritedEnv::NONE,
		&cli_core::THEME,
		app::unaugmented,
		dispatch,
	)
}
