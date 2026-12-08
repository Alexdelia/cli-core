use clap::Subcommand;
#[cfg(feature = "exec")]
use exec::ExecTarget;

#[derive(Clone, Debug, Subcommand)]
pub enum Command {
	#[cfg(feature = "exec")]
	#[command(about = "run a program as one logged task")]
	Exec(ExecTarget),
}
