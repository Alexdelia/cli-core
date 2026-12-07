use std::env;
use std::fs;
use std::path::Path;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use proc::test_support::live_terminal::LiveTerminal;
use proc::{End, Interrupt, Program, SpawnErrorKind};
use rustix::process::{Signal, getpid, kill_process};
use ui::{ChildExit, Stream, TaskOutcome, TerminalSize, label};

use crate::real_session::{
	bash, current_thread_runtime, output_list, program_on_path, real_session,
	real_session_on_own_stdio, real_session_signaled,
};

const INNER_ENV: &str = "TERMINAL_INPUT_INNER";
const INNER_TEST: &str = "terminal_input::tty_reader_on_a_controlling_terminal";
const TTY_READER: &str = "read -r line </dev/tty";
const TTY_ERROR: &str = "/dev/tty";
const ONE_PASSED: &str = "test result: ok. 1 passed;";
const HANG_LIMIT: Duration = Duration::from_secs(10);
const TERMINAL_SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };
const SESSION_PROBE: &str = "read -r pid _ _ _ pgid sid _ </proc/$$/stat; echo \"$pid $pgid $sid\"; sleep 300 & echo $!; : >\"$READY\"; wait";
const READY_ENV: &str = "READY";
const PROBE_INTERVAL: Duration = Duration::from_millis(10);
const PROBE_COUNT: usize = 300;

#[test]
#[ignore = "child of tty_reader_fails_instead_of_hanging, which gives it a controlling terminal"]
fn tty_reader_on_a_controlling_terminal() {
	if env::var_os(INNER_ENV).is_none() {
		return;
	}
	let run = real_session_on_own_stdio(async |session| {
		session.run(label!("bash"), None, bash(TTY_READER)).await
	});
	let finished = run.value.unwrap();
	assert!(
		matches!(finished.end, End::Exited(Some(ChildExit::Code(code))) if code != 0_i32),
		"{:?}",
		finished.end
	);
	assert_eq!(finished.outcome, TaskOutcome::Failed);
	assert!(
		output_list(&run.record_list).iter().any(|entry| {
			entry.0 == Stream::Stderr
				&& String::from_utf8_lossy(entry.1.as_bytes()).contains(TTY_ERROR)
		}),
		"{:?}",
		output_list(&run.record_list)
	);
}

#[test]
fn tty_reader_fails_instead_of_hanging() {
	let tmp = tempfile::tempdir().unwrap();
	let inner = Program::new(program_on_path("setsid"), tmp.path())
		.arg_list(["--ctty", "--wait"])
		.arg(env::current_exe().unwrap())
		.arg_list(["--exact", INNER_TEST, "--ignored", "--nocapture"])
		.env("PATH", env::var_os("PATH").unwrap_or_default())
		.env("HOME", tmp.path())
		.env("TMPDIR", tmp.path())
		.env(INNER_ENV, "1");
	let program = match env::var_os("LLVM_PROFILE_FILE") {
		Some(profile) => inner.env("LLVM_PROFILE_FILE", profile),
		None => inner,
	};
	let runtime = current_thread_runtime();
	let terminal_run = runtime.block_on(async {
		let clock = SystemClock::start();
		let terminal = LiveTerminal::start_answering(&program, TERMINAL_SIZE).unwrap();
		tokio::select! {
			finished = terminal.finish() => finished.unwrap(),
			() = clock.sleep(HANG_LIMIT) => panic!("the tty reader still runs after {HANG_LIMIT:?}"),
		}
	});
	let screen = String::from_utf8_lossy(&terminal_run.screen);
	assert_eq!(terminal_run.code, Some(0_i32), "{screen}");
	assert!(screen.contains(TTY_ERROR), "{screen}");
	assert!(screen.contains(ONE_PASSED), "{screen}");
}

#[test]
fn missing_program_still_refused() {
	let run = real_session(async |session| {
		let program = Program::new("no-such-program-xyz", "/");
		session.run(label!("tool"), None, program).await
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::SpawnFailed(SpawnErrorKind::NotFound));
	assert_eq!(output_list(&run.record_list), []);
}

fn stat_field_list(pid: &str) -> Option<Vec<String>> {
	let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
	stat.rsplit_once(") ")
		.map(|(_, rest)| rest.split_whitespace().map(str::to_owned).collect())
}

fn group_member_list(group: &str) -> Vec<String> {
	fs::read_dir("/proc").map_or_default(|entry_list| {
		entry_list
			.filter_map(Result::ok)
			.filter_map(|entry| entry.file_name().into_string().ok())
			.filter(|pid| {
				stat_field_list(pid)
					.is_some_and(|field_list| field_list[0] != "Z" && field_list[2] == group)
			})
			.collect()
	})
}

async fn group_left(group: &str) -> Vec<String> {
	let clock = SystemClock::start();
	let mut left = group_member_list(group);
	for _ in 0..PROBE_COUNT {
		if left.is_empty() {
			break;
		}
		clock.sleep(PROBE_INTERVAL).await;
		left = group_member_list(group);
	}
	left
}

async fn terminate_once_ready(ready: &Path) {
	let clock = SystemClock::start();
	for _ in 0..PROBE_COUNT {
		if ready.exists() {
			break;
		}
		clock.sleep(PROBE_INTERVAL).await;
	}
	kill_process(getpid(), Signal::TERM).unwrap();
}

#[test]
fn interrupt_ends_the_whole_session_group() {
	let tmp = tempfile::tempdir().unwrap();
	let ready = tmp.path().join("ready");
	let run = real_session_signaled(async |session| {
		let program = bash(SESSION_PROBE).env(READY_ENV, &ready).capture_stdout();
		let task = session.run(label!("bash"), None, program);
		let (finished, ()) = tokio::join!(task, terminate_once_ready(&ready));
		let done = finished.unwrap();
		let text = String::from_utf8(done.stdout).unwrap();
		let id_list: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
		let left = group_left(&id_list[0]).await;
		(id_list, left)
	});
	let (id_list, left) = run.value;
	assert_eq!(id_list.len(), 4, "{id_list:?}");
	assert_eq!(id_list[1], id_list[0]);
	assert_eq!(id_list[2], id_list[0]);
	assert!(left.is_empty(), "{left:?} still in the group");
	assert_eq!(run.interrupt, Some(Interrupt::Terminate));
}
