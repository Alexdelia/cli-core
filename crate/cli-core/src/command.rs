use clap::Subcommand;
#[cfg(feature = "shell")]
use completion::ShellCommand;
#[cfg(feature = "config")]
use config::ConfigCommand;
#[cfg(feature = "exec")]
use exec::ExecTarget;
#[cfg(feature = "replay")]
use replay::RunSelector;

#[derive(Clone, Debug, Subcommand)]
#[cfg_attr(
	not(any(feature = "exec", feature = "replay", feature = "shell")),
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
	#[command(about = "show a past run again")]
	Replay(RunSelector),
	#[cfg(feature = "replay")]
	#[command(about = "show the final state of a run, waiting for one still in progress")]
	Report(RunSelector),
	#[cfg(feature = "shell")]
	#[command(subcommand, about = "shell integration")]
	Shell(ShellCommand),
}
