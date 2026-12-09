use clap::Subcommand;
#[cfg(feature = "config")]
use config::ConfigCommand;
#[cfg(feature = "exec")]
use exec::ExecTarget;

#[derive(Clone, Debug, Subcommand)]
#[cfg_attr(not(feature = "exec"), derive(Copy))]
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
}
