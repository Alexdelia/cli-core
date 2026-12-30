use std::future::poll_fn;
use std::task::Poll;

use ui::label;

use crate::process_exit::{TOKEN_NAME, token_survivor_list};
use crate::real_session::{bash, finished_any, real_session, started_env_list};

const POLL_LIMIT: usize = 12;
const SCRIPT: &str =
	"trap '' TERM; echo a; setsid sleep 100 & echo b >&2; set -m; sleep 100 & wait";

fn assert_nothing_left(quiet: bool) {
	for poll_count in 0..POLL_LIMIT {
		let tmp = tempfile::tempdir().unwrap();
		let token = tmp.path().display().to_string();
		let run = real_session(async |session| {
			let plain = bash(SCRIPT).env(TOKEN_NAME, &token);
			let program = if quiet {
				plain.capture_quiet(1024)
			} else {
				plain
			};
			let mut running = session.run(label!("bash"), None, program);
			let mut left = poll_count;
			poll_fn(|context| {
				if left == 0 || running.as_mut().poll(context).is_ready() {
					return Poll::Ready(());
				}
				left = left.saturating_sub(1);
				context.waker().wake_by_ref();
				Poll::Pending
			})
			.await;
		});
		assert_eq!(token_survivor_list(&token), Vec::<i32>::new());
		let started = !started_env_list(&run.record_list).is_empty();
		assert_eq!(started, finished_any(&run.record_list));
	}
}

#[test]
fn run_dropped_after_any_poll_leaves_no_process_and_no_open_task() {
	assert_nothing_left(false);
}

#[test]
fn quiet_run_dropped_after_any_poll_leaves_no_process_and_no_open_task() {
	assert_nothing_left(true);
}
