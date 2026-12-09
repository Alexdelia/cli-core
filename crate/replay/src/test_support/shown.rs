use std::ffi::OsString;
use std::iter;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, run, unaugmented};
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use ui::test_support::captured::Captured;
use ui::test_support::captured_on::captured_on;
use ui::{ChildExit, OutputOption, Stream, Terminal};

use super::show_cli::{ShowCli, dispatch};

const TOOL: &str = "tool";

type Dispatch = fn(ShowCli, &[OsString], OutputOption, Context<'_>) -> Exit;

pub(crate) fn run_with(context: Context<'_>, word_list: &[&str]) -> Exit {
	let argument_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	let dispatch: Dispatch = dispatch;
	run::<ShowCli, Dispatch>(&argument_list, context, unaugmented, dispatch)
}

pub(crate) fn shown_in(
	sandbox: &Sandbox,
	mut captured: Captured,
	word_list: &[&str],
) -> (Exit, Captured) {
	let exit = run_with(sandbox.context(&mut captured.stdio), word_list);
	(exit, captured)
}

pub(crate) fn shown(sandbox: &Sandbox, word_list: &[&str]) -> (Exit, Captured) {
	shown_in(sandbox, captured_on(Terminal::default()), word_list)
}

pub(crate) fn executed_in(
	sandbox: &Sandbox,
	mut captured: Captured,
	option_list: &[&str],
	task_label: &str,
) -> Captured {
	let child = ScriptedChild::default()
		.chunk(Duration::ZERO, Stream::Stdout, &["built"])
		.exit(Duration::ZERO, Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&[TOOL], child);
	let context = Context {
		runner: &runner,
		..sandbox.context(&mut captured.stdio)
	};
	let word_list: Vec<&str> = iter::once("demo")
		.chain(option_list.iter().copied())
		.chain(["exec", "--label", task_label, "--", TOOL])
		.collect();
	assert_eq!(run_with(context, &word_list), Exit::Ok, "{word_list:?}");
	captured
}

pub(crate) fn executed(sandbox: &Sandbox, task_label: &str) -> String {
	executed_in(sandbox, captured_on(Terminal::default()), &[], task_label)
		.out
		.text()
		.unwrap()
}
