use std::time::Duration;

use app::Exit;
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use ui::ChildExit;

use crate::Probe;
use crate::test_support::doctor_run::doctored_by;
use crate::test_support::running_probe::{RunningProbe, TOOL};

fn tool_exiting(code: i32) -> ScriptedRunner {
	let child = ScriptedChild::default().exit(Duration::ZERO, Some(ChildExit::Code(code)));
	ScriptedRunner::default().child(&[TOOL], child)
}

fn row_list(text: &str) -> Vec<&str> {
	text.lines()
		.filter(|line| line.contains("{label}tool"))
		.collect()
}

#[test]
fn async_probe_awaits_the_session() {
	let probe_list: [&dyn Probe; 1] = [&RunningProbe];
	let runner = tool_exiting(0);
	let (exit, text) = doctored_by(&probe_list, &runner);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(runner.spawn_list(), [[TOOL]]);
	let row_list = row_list(&text);
	assert_eq!(row_list.len(), 2, "{text}");
	assert!(row_list[0].contains("{label}tool{/}"), "{text}");
	assert!(
		row_list[1].starts_with("{outcome}OK{/} {label}tool-check{/}"),
		"{text}"
	);
}

#[test]
fn failed_async_probe_is_a_missing_row() {
	let probe_list: [&dyn Probe; 1] = [&RunningProbe];
	let (exit, text) = doctored_by(&probe_list, &tool_exiting(1));
	assert_eq!(exit, Exit::Unavailable);
	assert!(text.contains("{keyword}help{/}: repair the tool"), "{text}");
}
