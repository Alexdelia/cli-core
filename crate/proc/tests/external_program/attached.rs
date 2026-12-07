use std::fs;
use std::time::Duration;

use clock::SystemClock;
use proc::{ChildEvent, End, Interrupt, Runner as _};
use rustix::process::getpgrp;
use ui::{ChildExit, ChildLine, Stream, TerminalSize, label};

use crate::real_session::{
	REAL, bash, current_thread_runtime, output_list, real_session, real_session_interrupted,
};

const WELL_UNDER_GRACE: Duration = Duration::from_secs(3);

#[test]
fn attached_child_output_stays_out_of_the_run_log() {
	let run = real_session(async |session| {
		let program = bash("echo attached >&2; exit 3")
			.attached()
			.capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(
		output_list(&run.record_list),
		Vec::<(Stream, ChildLine)>::new()
	);
	assert_eq!(run.value.stdout, Vec::<u8>::new());
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(3))));
}

#[test]
fn attached_child_shares_the_caller_process_group() {
	let tmp = tempfile::tempdir().unwrap();
	let pgid_file = tmp.path().join("pgid");
	let script = format!("cut -d' ' -f5 /proc/$$/stat >'{}'", pgid_file.display());
	let run = real_session(async |session| {
		let program = bash(&script).attached();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	let pgid: i32 = fs::read_to_string(&pgid_file)
		.unwrap()
		.trim()
		.parse()
		.unwrap();
	assert_eq!(pgid, getpgrp().as_raw_pid());
}

#[test]
fn interrupt_ends_an_attached_child() {
	let interrupt_list = vec![(Duration::from_millis(300), Interrupt::Interrupt)];
	let run = real_session_interrupted(interrupt_list, async |session| {
		let program = bash("exec sleep 37").attached();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Signal(2))));
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

#[test]
fn attached_child_ignores_resize() {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let mut child = REAL
		.spawn(&bash("exit 4").attached(), None, &clock)
		.unwrap();
	child
		.resize(TerminalSize {
			rows: 30,
			cols: 100,
		})
		.unwrap();
	assert_eq!(
		runtime.block_on(child.next()),
		Some(ChildEvent::Exited(Some(ChildExit::Code(4))))
	);
}
