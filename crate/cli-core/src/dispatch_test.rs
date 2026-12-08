use std::ffi::OsString;
use std::time::Duration;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, run, unaugmented};
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use ui::test_support::captured_on::captured_on;
use ui::{ChildExit, OutputOption, Terminal};

use crate::test_support::mounting_cli::{HELLO_EXIT, MountingCli, mounted_dispatch};

type Dispatch = fn(MountingCli, &[OsString], OutputOption, Context<'_>) -> Exit;

fn run_mounted(runner: &ScriptedRunner, word_list: &[&str]) -> (Exit, String) {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let context = Context {
		runner,
		..sandbox.context(&mut captured.stdio)
	};
	let argument_list: Vec<OsString> = word_list.iter().map(OsString::from).collect();
	let dispatch: Dispatch = mounted_dispatch;
	let exit = run::<MountingCli, Dispatch>(&argument_list, context, unaugmented, dispatch);
	(exit, captured.out.text().unwrap())
}

#[test]
fn exec_runs_through_the_core_dispatch() {
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(4)));
	let runner = ScriptedRunner::default().child(&["tool"], child);
	let (exit, out) = run_mounted(&runner, &["demo", "exec", "--", "tool"]);
	assert_eq!(exit, Exit::Code(4));
	assert!(out.contains("KO tool "), "{out}");
	assert_eq!(runner.spawn_list(), [["tool"]]);
}

#[test]
fn app_command_is_not_taken_by_the_core_dispatch() {
	let runner = ScriptedRunner::default();
	let (exit, out) = run_mounted(&runner, &["demo", "hello"]);
	assert_eq!(exit, HELLO_EXIT);
	assert_eq!(out, "");
	assert_eq!(runner.spawn_list(), Vec::<Vec<String>>::new());
}
