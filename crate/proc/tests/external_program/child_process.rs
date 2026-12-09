use std::cell::RefCell;
use std::env;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process;
use std::time::Duration;

use tempfile::TempDir;

use clock::SystemClock;
use proc::test_support::debug_record::debug_list;
use proc::{ChildEvent, End, Program, Runner as _, Signal, SpawnErrorKind};
use rustix::process::getpgrp;
use ui::{ChildExit, ChildLine, Stream, TaskOutcome, label};

use crate::real_session::{
	PIPE_PROBE, REAL, bash, current_thread_runtime, finished_with, output_list, program_on_path,
	real_session, run_task_debug_list, started_env_list,
};

const WELL_UNDER_GRACE: Duration = Duration::from_secs(2);

fn line(text: &str) -> ChildLine {
	ChildLine::new(text)
}

fn executable_file(content: &[u8], mode: u32) -> (TempDir, PathBuf) {
	let tmp = tempfile::tempdir().unwrap();
	let path = tmp.path().join("tool");
	fs::write(&path, content).unwrap();
	fs::set_permissions(&path, Permissions::from_mode(mode)).unwrap();
	(tmp, path)
}

#[test]
fn child_off_a_terminal_gets_pipe_set_and_no_pager() {
	for program in [bash(PIPE_PROBE), bash(PIPE_PROBE).capture_stdout()] {
		let run =
			real_session(async |session| session.run(label!("bash"), None, program).await.unwrap());
		assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
		assert_eq!(
			output_list(&run.record_list),
			[
				(Stream::Stdout, line("pipe")),
				(Stream::Stdout, line("unpaged")),
			]
		);
		assert_eq!(started_env_list(&run.record_list), [Vec::new()]);
	}
}

#[test]
fn captured_program_streams_stdout_and_stderr_apart() {
	let run = real_session(async |session| {
		let program = bash("echo out; echo err >&2; exit 3").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(3))));
	assert_eq!(run.value.outcome, TaskOutcome::Failed);
	assert_eq!(run.value.stdout, b"out\n");
	let output_list = output_list(&run.record_list);
	assert_eq!(output_list.len(), 2);
	assert!(output_list.contains(&(Stream::Stdout, line("out"))));
	assert!(output_list.contains(&(Stream::Stderr, line("err"))));
	assert!(finished_with(
		&run.record_list,
		TaskOutcome::Failed,
		ChildExit::Code(3)
	));
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
}

#[test]
fn stderr_apart_is_returned_beside_stdout() {
	let run = real_session(async |session| {
		let program = bash("echo out; echo err >&2")
			.capture_stdout()
			.capture_stderr_apart();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.stdout, b"out\n");
	assert_eq!(run.value.stderr, b"err\n");
}

#[test]
fn unterminated_last_line_is_flushed_at_eof() {
	let run = real_session(async |session| {
		let program = bash("printf 'a\\rb\\rc'").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(
		output_list(&run.record_list),
		[(Stream::Stdout, line("a\rb\rc"))]
	);
	assert_eq!(run.value.stdout, b"a\rb\rc\n");
}

#[test]
fn child_runs_in_its_own_group() {
	let run = real_session(async |session| {
		let program =
			bash("read -r _ _ _ _ pgid _ < /proc/$$/stat; echo \"$$ $pgid\"").capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	let text = String::from_utf8(run.value.stdout).unwrap();
	let id_list = text
		.split_whitespace()
		.map(str::parse)
		.collect::<Result<Vec<i32>, _>>()
		.unwrap();
	let test_group = getpgrp().as_raw_pid();
	assert_eq!(id_list[1], id_list[0]);
	assert_ne!(id_list[1], test_group);
}

#[test]
fn run_reporting_gives_the_child_pid() {
	let stat = RefCell::new(Vec::new());
	let report = |pid: u32| {
		let read = fs::read_to_string(format!("/proc/{pid}/stat"));
		stat.borrow_mut().push((pid, read.ok()));
	};
	let run = real_session(async |session| {
		let program = bash("echo $$").capture_stdout();
		session
			.run_reporting(label!("bash"), None, program, &report)
			.await
			.unwrap()
	});
	let echoed: u32 = String::from_utf8(run.value.stdout)
		.unwrap()
		.trim()
		.parse()
		.unwrap();
	let stat_list = stat.into_inner();
	assert_eq!(stat_list.len(), 1);
	let (pid, read) = stat_list[0].clone();
	assert_eq!(pid, echoed);
	let field_list: Vec<String> = read
		.as_deref()
		.expect("no stat for the running child")
		.rsplit_once(") ")
		.expect("malformed stat")
		.1
		.split_whitespace()
		.map(str::to_owned)
		.collect();
	assert_eq!(field_list[1], process::id().to_string());
}

#[test]
fn leftover_group_member_is_stopped_after_exit() {
	let run = real_session(async |session| {
		let program = bash("sleep 100 & echo $!").capture_stdout();
		let leftover = session.run(label!("bash"), None, program).await.unwrap();
		let pid = String::from_utf8(leftover.stdout.clone()).unwrap();
		let probe = bash(&format!(
			"pid={}; for _ in $(seq 200); do kill -0 $pid 2>/dev/null || exit 0; \
			 [ \"$(cut -d' ' -f3 /proc/$pid/stat 2>/dev/null)\" = Z ] && exit 0; sleep 0.01; done; exit 1",
			pid.trim()
		));
		let gone = session.run(label!("probe"), None, probe).await.unwrap();
		(leftover, gone)
	});
	let (leftover, gone) = run.value;
	assert_eq!(leftover.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(gone.end, End::Exited(Some(ChildExit::Code(0))));
	assert!(run.elapsed < WELL_UNDER_GRACE);
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
}

#[test]
fn env_override_reaches_child() {
	let run = real_session(async |session| {
		let program = bash("printf '%s\\n' \"$GREETING\"")
			.env("GREETING", "hello")
			.capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.stdout, b"hello\n");
	assert_eq!(run.value.outcome, TaskOutcome::Passed);
}

#[test]
fn exec_format_error_fails_the_task() {
	let (_tmp, path) = executable_file(b"\x7fELFgarbage", 0o755);
	let run = real_session(async |session| {
		let program = Program::new(&path, "/");
		session.run(label!("tool"), None, program).await.unwrap()
	});
	assert!(
		matches!(run.value.end, End::Exited(Some(ChildExit::Code(code))) if code != 0_i32),
		"{:?}",
		run.value.end
	);
	assert_eq!(run.value.outcome, TaskOutcome::Failed);
}

#[test]
fn missing_program_is_not_found() {
	let run = real_session(async |session| {
		let program = Program::new("demo-no-such-program", "/");
		session.run(label!("tool"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::SpawnFailed(SpawnErrorKind::NotFound));
}

#[test]
fn non_executable_file_is_not_executable() {
	let (_tmp, path) = executable_file(b"#!/bin/sh\n", 0o644);
	let run = real_session(async |session| {
		let program = Program::new(&path, "/");
		session.run(label!("tool"), None, program).await.unwrap()
	});
	assert_eq!(
		run.value.end,
		End::SpawnFailed(SpawnErrorKind::NotExecutable)
	);
}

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

#[test]
fn program_named_like_an_option_still_runs() {
	let tmp = tempfile::tempdir().unwrap();
	let option_like = tmp.path().join("-c");
	fs::write(
		&option_like,
		format!("#!{}\necho ran\n", program_on_path("bash").display()),
	)
	.unwrap();
	fs::set_permissions(&option_like, Permissions::from_mode(0o755)).unwrap();
	let mut search_path = tmp.path().as_os_str().to_owned();
	search_path.push(":");
	search_path.push(env::var_os("PATH").unwrap_or_default());
	let run = real_session(async |session| {
		let program = Program::new("-c", "/")
			.env("PATH", search_path)
			.capture_stdout();
		session.run(label!("tool"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(run.value.stdout, b"ran\n");
}
