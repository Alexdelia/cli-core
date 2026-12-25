use std::ffi::OsString;

use clap::{FromArgMatches as _, Parser};
use ui::OutputOption;

use crate::leading_output_flag::output_flag_before_subcommand;
use crate::parse_error::{parse_error_color, write_parse_error};
use crate::{Augment, Context, Exit, OutputArg, command};

pub fn run<C, D>(
	argument_list: &[OsString],
	context: Context<'_>,
	augment: Augment,
	dispatch: D,
) -> Exit
where
	C: Parser,
	D: FnOnce(C, &[OsString], OutputOption, Context<'_>) -> Exit,
{
	let command = command::<C>(context.env.app, augment);
	let parsed = output_flag_before_subcommand(command, argument_list)
		.try_get_matches_from(argument_list)
		.and_then(|matches| C::from_arg_matches(&matches).map(|cli| (cli, matches)))
		.and_then(|(cli, matches)| {
			OutputArg::from_arg_matches(&matches).map(|output| (cli, output.option()))
		});
	match parsed {
		Ok((cli, option)) => dispatch(cli, argument_list, option, context),
		Err(error) => {
			let color = parse_error_color(&error, *context.stdio.terminal(), &context.env.ui);
			write_parse_error(&error, context.stdio, color)
		}
	}
}
