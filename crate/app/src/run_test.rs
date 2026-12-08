use std::ffi::OsString;

use ui::test_support::captured_on::captured_on;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{OutputOption, Terminal};

use crate::test_support::demo_cli::{DemoCli, DemoCommand};
use crate::test_support::sandbox::Sandbox;
use crate::{Context, Exit, run, unaugmented};

const DISPATCHED: Exit = Exit::Code(9);
const TERMINAL: Terminal = Terminal {
	is_terminal: true,
	size: None,
	stderr_is_terminal: true,
};

type Dispatch = fn(DemoCli, &[OsString], OutputOption, Context<'_>) -> Exit;

struct Outcome {
	err: SharedBuffer,
	exit: Exit,
	out: SharedBuffer,
}

fn echo(
	cli: DemoCli,
	argument_list: &[OsString],
	option: OutputOption,
	context: Context<'_>,
) -> Exit {
	let command = cli.command;
	let stdio = context.stdio;
	let line = format!(
		"{command:?} {} {:?} {:?}\n",
		argument_list.len(),
		option.markup,
		option.color
	);
	stdio.machine().out(&line).unwrap();
	DISPATCHED
}

fn run_demo(terminal: Terminal, argument_list: &[&str]) -> Outcome {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(terminal);
	let os_list: Vec<OsString> = argument_list.iter().map(OsString::from).collect();
	let dispatch: Dispatch = echo;
	let exit = run::<DemoCli, Dispatch>(
		&os_list,
		sandbox.context(&mut captured.stdio),
		unaugmented,
		dispatch,
	);
	Outcome {
		err: captured.err,
		exit,
		out: captured.out,
	}
}

#[test]
fn parsed_command_reaches_dispatch_with_its_option_and_argument_list() {
	let outcome = run_demo(Terminal::default(), &["demo", "--markup", "greet", "world"]);
	assert_eq!(outcome.exit, DISPATCHED);
	assert_eq!(
		outcome.out.text().unwrap(),
		format!(
			"{:?} 4 true None\n",
			DemoCommand::Greet {
				name: "world".to_owned()
			}
		)
	);
	assert_eq!(outcome.err.text().unwrap(), "");
}

#[test]
fn unknown_subcommand_is_usage_error() {
	let outcome = run_demo(Terminal::default(), &["demo", "bogus"]);
	assert_eq!(outcome.exit, Exit::Usage);
	assert_eq!(outcome.exit.code(), 64_i32);
	assert_eq!(outcome.out.text().unwrap(), "");
	assert!(
		outcome
			.err
			.text()
			.unwrap()
			.contains("unrecognized subcommand 'bogus'")
	);
}

#[test]
fn missing_argument_is_usage_error_on_stderr() {
	let outcome = run_demo(Terminal::default(), &["demo"]);
	assert_eq!(outcome.exit, Exit::Usage);
	assert!(outcome.err.text().unwrap().contains("Usage: demo"));
}

#[test]
fn help_goes_to_stdout_in_color_when_terminal() {
	let outcome = run_demo(TERMINAL, &["demo", "--help"]);
	assert_eq!(outcome.exit, Exit::Ok);
	assert!(outcome.out.text().unwrap().contains("\x1b["));
	assert_eq!(outcome.err.text().unwrap(), "");
}

#[test]
fn help_is_plain_when_stdout_is_not_a_terminal() {
	let outcome = run_demo(Terminal::default(), &["demo", "--help"]);
	assert_eq!(outcome.exit, Exit::Ok);
	let help = outcome.out.text().unwrap();
	assert!(help.contains("a demo app"));
	assert!(!help.contains('\x1b'));
}

#[test]
fn version_goes_to_out() {
	let outcome = run_demo(Terminal::default(), &["demo", "-V"]);
	assert_eq!(outcome.exit, Exit::Ok);
	assert_eq!(outcome.out.text().unwrap(), "demo 1.2.3\n");
	assert_eq!(outcome.err.text().unwrap(), "");
}

#[test]
fn parse_error_is_colored_when_stderr_is_a_terminal() {
	let outcome = run_demo(TERMINAL, &["demo", "bogus"]);
	assert_eq!(outcome.exit, Exit::Usage);
	assert!(outcome.err.text().unwrap().contains("\x1b["));
}

#[test]
fn missing_positional_is_usage_error() {
	let outcome = run_demo(Terminal::default(), &["demo", "greet"]);
	assert_eq!(outcome.exit, Exit::Usage);
}

#[test]
fn output_options_work_on_a_cli_that_does_not_declare_them() {
	let outcome = run_demo(Terminal::default(), &["demo", "--color", "never", "hello"]);
	assert_eq!(outcome.exit, DISPATCHED);
	assert_eq!(outcome.out.text().unwrap(), "Hello 4 false Some(Never)\n");
}
