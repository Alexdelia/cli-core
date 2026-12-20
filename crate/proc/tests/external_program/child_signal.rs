use crate::child_line::WELL_UNDER_GRACE;
use crate::real_session::{REAL, bash, current_thread_runtime, real_session, run_task_debug_list};
use clock::SystemClock;
use proc::test_support::debug_record::debug_list;
use proc::{ChildEvent, End, Runner as _, Signal};
use ui::{ChildExit, TaskOutcome, label};

#[test]
fn killed_child_reports_its_signal() {
	let run = real_session(async |session| {
		session
			.run(label!("bash"), None, bash("kill -KILL $$"))
			.await
			.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Signal(9))));
	assert_eq!(run.value.outcome, TaskOutcome::Failed);
}

#[test]
fn signal_to_a_gone_group_is_a_debug_record() {
	let run = real_session(async |session| {
		let program = bash(
			"set -m; { while kill -0 $$ 2>/dev/null; do sleep 0.01; done; sleep 0.1; } & echo started",
		);
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	let debug_list = run_task_debug_list(&run.record_list);
	assert_eq!(debug_list.len(), 1);
	assert!(debug_list[0].starts_with("cannot send Terminate to the process group: "));
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

#[test]
fn flooding_leftover_member_is_stopped() {
	let run = real_session(async |session| {
		let program = bash("yes \"$(printf %0999d 0)\" & echo started");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

fn shell_pid(stdout: Vec<u8>) -> u32 {
	String::from_utf8(stdout).unwrap().trim().parse().unwrap()
}

#[test]
fn spawn_writes_a_debug_record() {
	let run = real_session(async |session| {
		let program = bash("echo $$").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	let pid = shell_pid(run.value.stdout);
	assert_eq!(
		debug_list(&run.record_list),
		[(
			"proc::real::spawn".to_owned(),
			format!("spawned argv=[\"bash\", \"-c\", \"echo $$\"] pid={pid}")
		)]
	);
}

#[test]
fn signal_sent_writes_a_debug_record() {
	let run = real_session(async |session| {
		let program = bash("sleep 100 & echo $$").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	let pid = shell_pid(run.value.stdout);
	let sent = (
		"proc::real::process_child".to_owned(),
		format!("signal sent signal=Terminate pgid={pid}"),
	);
	assert!(debug_list(&run.record_list).contains(&sent));
}

#[test]
fn group_signal_right_after_spawn_reaches_the_child() {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let mut child = REAL.spawn(&bash("exec sleep 37"), None, &clock).unwrap();
	child.signal(Signal::Terminate).unwrap();
	let exit = runtime.block_on(async {
		let mut exit = None;
		while let Some(event) = child.next().await {
			if let ChildEvent::Exited(status) = event {
				exit = status;
			}
		}
		exit
	});
	assert_eq!(exit, Some(ChildExit::Signal(15)));
}
