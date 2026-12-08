mod cli;
mod demo_run_setting;
#[cfg(test)]
mod demo_run_setting_test;
mod demo_schema;
#[cfg(test)]
mod demo_schema_test;
mod dispatch;
mod hello;

use std::process::ExitCode;

use app::AppId;
use cli_core::Mount;
use cli_core::config::SchemaView;
use cli_core::proc::UninheritedEnv;

use crate::cli::Cli;
use crate::demo_run_setting::DemoRunSetting;
use crate::demo_schema::DemoSchema;
use crate::dispatch::dispatch;

const APP: AppId = AppId {
	about: "demo app mounting the cli-core commands",
	env_prefix: "DEMO",
	name: "demo",
	scope: None,
	version: env!("CARGO_PKG_VERSION"),
};

fn main() -> ExitCode {
	let mount = Mount {
		config: &SchemaView::<DemoSchema>::new(()),
	};
	app::main::<Cli, _>(
		APP,
		UninheritedEnv::NONE,
		&cli_core::THEME,
		&DemoRunSetting,
		app::unaugmented,
		|cli, argument_list, option, context| dispatch(cli, argument_list, option, &mount, context),
	)
}
