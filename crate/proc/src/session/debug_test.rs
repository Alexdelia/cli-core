use std::io;

use clock::{Clock as _, SystemClock};
use tokio::runtime::Builder;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::run_input::at;
use ui::{EventLog, label};

use super::{RunHook, SessionSetup};
use crate::diagnostic::{PreSessionBuffer, default_log_filter};
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_input::{PLAIN, header, stdio};
use crate::test_support::scripted_interrupt::ScriptedInterrupt;
use crate::test_support::scripted_runner::ScriptedRunner;

#[test]
fn session_and_task_handle_debug_hide_their_internals() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		(format!("{session:?}"), format!("{task:?}"))
	});
	let (session_debug, task_debug) = run.end.value;
	assert_eq!(session_debug, "Session { .. }");
	assert_eq!(task_debug, "TaskHandle { id: TaskId(0), .. }");
}

#[test]
fn run_hook_debug_hides_its_callbacks() {
	assert_eq!(format!("{:?}", RunHook::default()), "RunHook { .. }");
}

#[test]
fn session_setup_debug_shows_the_terminal_state() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let runtime = Builder::new_current_thread().build().unwrap();
	let clock = SystemClock::at(at(0));
	let mut output = stdio(Box::new(io::sink()));
	let log = EventLog::open(
		&mut output,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let runner = ScriptedRunner::default();
	let signal_source = ScriptedInterrupt::new(Vec::new());
	let setup = SessionSetup {
		clock: &clock,
		log,
		log_filter: default_log_filter(),
		on_terminal: false,
		pre_session: PreSessionBuffer::default(),
		runner: &runner,
		runtime: &runtime,
		signal_source: &signal_source,
		size: None,
		terminal_input: None,
	};
	assert_eq!(
		format!("{setup:?}"),
		"SessionSetup { on_terminal: false, size: None, .. }"
	);
}
