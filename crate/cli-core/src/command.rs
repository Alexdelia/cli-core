use clap::Subcommand;
#[cfg(feature = "shell")]
use completion::ShellCommand;
#[cfg(feature = "config")]
use config::ConfigCommand;
#[cfg(feature = "exec")]
use exec::ExecTarget;
#[cfg(feature = "replay")]
use replay::REPLAY_ABOUT;
#[cfg(feature = "run-view")]
use replay::{REPORT_ABOUT, RunSelector};

#[derive(Clone, Debug, Subcommand)]
#[cfg_attr(
	not(any(feature = "exec", feature = "run-view", feature = "shell")),
	derive(Copy)
)]
pub enum Command {
	#[cfg(feature = "config")]
	#[command(subcommand, about = "user config file")]
	Config(ConfigCommand),
	#[cfg(feature = "doctor")]
	#[command(about = "check the tools this app needs")]
	Doctor,
	#[cfg(feature = "exec")]
	#[command(about = "run a program as one logged task")]
	Exec(ExecTarget),
	#[cfg(feature = "replay")]
	#[command(about = REPLAY_ABOUT)]
	Replay(RunSelector),
	#[cfg(feature = "run-view")]
	#[command(about = REPORT_ABOUT)]
	Report(RunSelector),
	#[cfg(feature = "shell")]
	#[command(subcommand, about = "shell integration")]
	Shell(ShellCommand),
}
