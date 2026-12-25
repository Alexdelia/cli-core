use std::ffi::{OsStr, OsString};
use std::mem;

use clap::{Arg, ArgAction, Args as _, Command};

use crate::OutputArg;

const HELP_SUBCOMMAND: &str = "help";
const LONG_PREFIX: &str = "--";
const VALUE_FLAG_WIDTH: usize = 2;

pub(crate) fn output_flag_before_subcommand(
	command: Command,
	argument_list: &[OsString],
) -> Command {
	match argument_list.split_first() {
		Some((_program, typed)) => allowed_before_subcommand(command, typed),
		None => command,
	}
}

fn allowed_before_subcommand(command: Command, typed: &[OsString]) -> Command {
	let width = leading_flag_width(typed);
	let Some((name, rest)) = typed.get(width..).and_then(<[OsString]>::split_first) else {
		return command;
	};
	let only_output_flag = width > 0 && is_subcommand(&command, name);
	let conflict = command.is_args_conflicts_with_subcommands_set() && !only_output_flag;
	let mut allowed = command.args_conflicts_with_subcommands(conflict);
	if let Some(nested) = allowed.find_subcommand_mut(name) {
		*nested = allowed_before_subcommand(mem::take(nested), rest);
	}
	allowed
}

fn is_subcommand(command: &Command, name: &OsStr) -> bool {
	command.find_subcommand(name).is_some()
		|| (name == HELP_SUBCOMMAND && !command.is_disable_help_subcommand_set())
}

fn leading_flag_width(typed: &[OsString]) -> usize {
	let output = OutputArg::augment_args(Command::default());
	let mut width = 0_usize;
	while let Some(flag_width) = typed.get(width).and_then(|word| flag_width(&output, word)) {
		width = width.saturating_add(flag_width);
	}
	width
}

fn flag_width(output: &Command, word: &OsStr) -> Option<usize> {
	let flag = word.to_str()?.strip_prefix(LONG_PREFIX)?;
	let (name, attached) = flag
		.split_once('=')
		.map_or((flag, false), |(name, _)| (name, true));
	let argument = output
		.get_arguments()
		.filter(|argument| is_option(argument))
		.find(|argument| argument.get_long() == Some(name))?;
	Some(if argument.get_action().takes_values() && !attached {
		VALUE_FLAG_WIDTH
	} else {
		1
	})
}

fn is_option(argument: &Arg) -> bool {
	argument.is_global_set() && !matches!(*argument.get_action(), ArgAction::Help)
}
