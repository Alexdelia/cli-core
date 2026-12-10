use std::path::{Path, PathBuf};

use app::{Context, Exit};
use clap::Subcommand;

use crate::{ShellKind, render_bash};

#[derive(Clone, Debug, PartialEq, Eq, Subcommand)]
pub enum ShellCommand {
	#[command(about = "print shell rc code: completion, alias completion")]
	Init {
		#[arg(long, help = "path of the complete_alias script", value_parser = absolute_path)]
		complete_alias: PathBuf,
		#[arg(help = "target shell")]
		shell: ShellKind,
	},
}

#[must_use]
pub fn shell_command(command: ShellCommand, extra: &[&'static str], context: Context<'_>) -> Exit {
	match command {
		ShellCommand::Init {
			complete_alias,
			shell: ShellKind::Bash,
		} => bash_init(&complete_alias, extra, context),
	}
}

fn bash_init(complete_alias: &Path, extra: &[&'static str], context: Context<'_>) -> Exit {
	let stdio = context.stdio;
	let mut script = Vec::new();
	render_bash(context.env.app, complete_alias, extra, &mut script)
		.and_then(|()| stdio.machine().out(&String::from_utf8_lossy(&script)))
		.map_or(Exit::IoError, |()| Exit::Ok)
}

fn absolute_path(value: &str) -> Result<PathBuf, String> {
	let path = PathBuf::from(value);
	if path.is_absolute() {
		Ok(path)
	} else {
		Err(format!("'{value}' is not an absolute path"))
	}
}
