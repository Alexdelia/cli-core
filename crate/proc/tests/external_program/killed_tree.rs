use std::cell::Cell;

use clock::SystemClock;
use proc::{Real, RunHook, Runner as _, Signal, UninheritedEnv};
use tokio::sync::Notify;
use ui::{ChildLine, label};

use crate::process_exit::{TOKEN_NAME, token_survivor_list};
use crate::real_session::{bash, current_thread_runtime, real_session};

const FORK_ROUND_COUNT: usize = 3;
const ROUND_COUNT: usize = 5;
const TOLD_NAME: &str = "SIBLING_DEATH_FILE";

const END_OF_INPUT: &str =
	"sleep 9 | bash -c 'echo up; while read -r; do :; done; echo x >\"$SIBLING_DEATH_FILE\"'";
const END_OF_INPUT_BESIDE_WORKERS: &str = "sleep 9 | (for _ in 1 2 3 4 5 6 7 8; do sleep 9 & done
bash -c 'echo up; while read -r; do :; done; echo x >\"$SIBLING_DEATH_FILE\"')";
const JOB_COUNT: usize = 8;
const JOB_LIST_IGNORING_HANG_UP: &str = "trap '' HUP; set -m; for _ in 1 2 3 4 5 6 7 8; do
sleep 9 | bash -c 'echo up; while read -r; do :; done; echo x >\"$SIBLING_DEATH_FILE\"' & done; wait";
const JOB_ROUND_COUNT: usize = 2;
const JOB_WITHOUT_ITS_PARENT: &str = "trap '' HUP; set -m; for _ in 1 2 3 4 5 6 7 8; do
(sleep 9 | bash -c 'echo up; while read -r; do :; done; echo x >\"$SIBLING_DEATH_FILE\"' & sleep 9) & done; wait";
const SESSION_FORKER: &str =
	"echo up; while ((SECONDS < 30)); do setsid sleep 8 & sleep 0.002; done";
const WATCHER: &str =
	"sleep 9 & worker=$!; for _ in 1 2 3 4 5 6 7 8; do sleep 9 & done; bash -c 'echo up
while read -r _ _ state _ <\"/proc/$1/stat\" && [ \"$state\" != Z ]; do :; done 2>/dev/null
echo x >\"$SIBLING_DEATH_FILE\"' bash \"$worker\" & wait";

fn assert_no_process_outlives_another(script: &str, line_count: usize, round_count: usize) {
	for round in 0..round_count {
		let tmp = tempfile::tempdir().unwrap();
		let token = tmp.path().display().to_string();
		let told = tmp.path().join("told");
		let _run = real_session(async |session| {
			let ready = Notify::new();
			let left = Cell::new(line_count);
			let line = |_: &ChildLine| {
				left.set(left.get().saturating_sub(1));
				if left.get() == 0 {
					ready.notify_one();
				}
			};
			let hook = RunHook {
				line: &line,
				..RunHook::default()
			};
			let program = bash(script)
				.env(TOKEN_NAME, &token)
				.env(TOLD_NAME, told.display().to_string());
			tokio::select! {
				_finished = session.run_hooked(label!("bash"), None, program, hook) => {}
				() = ready.notified() => {}
			}
		});
		assert_eq!(token_survivor_list(&token), Vec::<i32>::new());
		assert!(!told.exists(), "round {round}: {script}");
	}
}

#[test]
fn dropped_reader_never_takes_the_death_of_its_writer_for_the_end() {
	assert_no_process_outlives_another(END_OF_INPUT, 1, ROUND_COUNT);
}

#[test]
fn dropped_reader_beside_workers_never_takes_a_death_for_the_end() {
	assert_no_process_outlives_another(END_OF_INPUT_BESIDE_WORKERS, 1, ROUND_COUNT);
}

#[test]
fn dropped_watcher_never_sees_the_death_of_its_worker() {
	assert_no_process_outlives_another(WATCHER, 1, ROUND_COUNT);
}

#[test]
fn dropped_job_ignoring_a_hang_up_never_wakes_when_its_shell_dies() {
	assert_no_process_outlives_another(JOB_LIST_IGNORING_HANG_UP, JOB_COUNT, JOB_ROUND_COUNT);
}

#[test]
fn dropped_job_beside_its_shell_never_wakes_when_another_dies() {
	assert_no_process_outlives_another(JOB_WITHOUT_ITS_PARENT, JOB_COUNT, JOB_ROUND_COUNT);
}

#[test]
fn note_then_signal_then_session_kill_leaves_no_forked_session() {
	for round in 0..FORK_ROUND_COUNT {
		let tmp = tempfile::tempdir().unwrap();
		let token = tmp.path().display().to_string();
		current_thread_runtime().block_on(async {
			let clock = SystemClock::start();
			let program = bash(SESSION_FORKER).env(TOKEN_NAME, &token);
			let mut child = Real::new(UninheritedEnv::NONE)
				.spawn(&program, None, &clock)
				.unwrap();
			let _first = child.next().await;
			child.note_session(Signal::Terminate);
			child.note_session(Signal::Kill);
			child.signal(Signal::Kill).unwrap();
			child.kill_session();
		});
		assert_eq!(
			token_survivor_list(&token),
			Vec::<i32>::new(),
			"round {round}"
		);
	}
}
