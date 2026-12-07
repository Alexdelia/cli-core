use std::env;
use std::fs;
use std::path::Path;

use clock::SystemClock;
use proc::{ChildEvent, Program, Real, Runner, UninheritedEnv};
use ui::{ChildLine, label};

use crate::real_session::{
	Time, bash, current_thread_runtime, live_size, real_interactive_session_on,
	real_session_on_own_stdio_on, real_terminal_session_on,
};

const PROBE: &str = "echo \"home:${HOME-unset}\"";
const UNSET: &str = "home:unset\n";

pub(crate) fn listed_name() -> UninheritedEnv {
	assert!(env::var_os("HOME").is_some(), "the parent must have HOME");
	UninheritedEnv::new(&["HOME"])
}

fn listed() -> Real {
	Real::new(listed_name())
}

pub(crate) fn probed_line_list(runner: &dyn Runner) -> Vec<ChildLine> {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let mut child = runner.spawn(&bash(PROBE), None, &clock).unwrap();
	runtime.block_on(async {
		let mut line_list = Vec::new();
		while let Some(event) = child.next().await {
			if let ChildEvent::Chunk(chunk) = event {
				line_list.extend(chunk.line_list);
			}
		}
		line_list
	})
}

fn marker_probe(marker: &Path) -> Program {
	bash(&format!(
		"echo \"home:${{HOME-unset}}\" > '{}'",
		marker.display()
	))
}

#[test]
fn real_runner_drops_a_listed_name_the_parent_has() {
	assert_eq!(
		probed_line_list(&listed()),
		vec![ChildLine::new("home:unset")]
	);
}

#[test]
fn real_runner_without_a_list_keeps_the_parent_name() {
	let line_list = probed_line_list(&Real::new(UninheritedEnv::NONE));
	let parent_home = env::var("HOME").unwrap_or_else(|_| "unset".to_owned());
	assert_eq!(
		line_list,
		vec![ChildLine::new(format!("home:{parent_home}"))]
	);
}

#[test]
fn pty_child_never_inherits_an_uninherited_name() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let _run = real_terminal_session_on(&listed(), None, async |session| {
		let program = marker_probe(&marker);
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(fs::read_to_string(&marker).unwrap(), UNSET);
}

#[test]
fn stderr_pty_child_never_inherits_an_uninherited_name() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let _run = real_terminal_session_on(&listed(), None, async |session| {
		let program = marker_probe(&marker).capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(fs::read_to_string(&marker).unwrap(), UNSET);
}

#[test]
fn attached_child_never_inherits_an_uninherited_name() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let _run = real_session_on_own_stdio_on(&listed(), async |session| {
		let program = marker_probe(&marker).attached();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(fs::read_to_string(&marker).unwrap(), UNSET);
}

#[test]
fn passthrough_child_never_inherits_an_uninherited_name() {
	let tmp = tempfile::tempdir().unwrap();
	let marker = tmp.path().join("marker");
	let _run = real_interactive_session_on(
		&listed(),
		Time::Real,
		live_size(),
		async |session, _user| {
			let program = marker_probe(&marker).passthrough();
			session.run(label!("bash"), None, program).await.unwrap()
		},
	);
	assert_eq!(fs::read_to_string(&marker).unwrap(), UNSET);
}
