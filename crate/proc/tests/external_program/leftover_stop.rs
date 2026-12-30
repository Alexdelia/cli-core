use std::time::Duration;

use proc::{RunBound, RunHook, RunStop};
use tokio::sync::Notify;
use ui::{ChildLine, TaskOutcome};

use crate::left_daemon::{LeftDaemon, left_by};

const CLOSED: &str = ">/dev/null 2>&1";
const HELD: &str = "";
const IGNORES_THE_STOP: &str = "";
const LONG_GRACE: Duration = Duration::from_mins(1);
const PLACE_LIST: [(&str, bool); 3] = [("", false), ("set -m;", false), ("setsid", true)];
const SHORT_GRACE: Duration = Duration::from_millis(200);
const TELLS_THE_STOP: &str = r#"sleep 0.1; echo term >>\"$MARK_FILE\"; exit"#;

fn bound_by(grace: Duration) -> RunBound<'static> {
	RunBound {
		grace: Some(grace),
		..RunBound::default()
	}
}

fn daemon(place: &str, on_stop: &str, output: &str) -> String {
	format!(
		r#"({place} bash -c 'trap "{on_stop}" TERM; echo $$ >"$DAEMON_FILE"; while :; do sleep 0.01; done' {output} &)
until [ -s "$DAEMON_FILE" ]; do sleep 0.01; done"#
	)
}

fn is_told(left: &LeftDaemon) -> bool {
	left.run
		.leftover_list
		.iter()
		.any(|leftover| leftover.pid == left.pid && leftover.name == "bash")
}

fn assert_stopped_politely(output: &str) {
	for (place, is_named) in PLACE_LIST {
		let script = daemon(place, TELLS_THE_STOP, output);
		let left = left_by(&script, is_named, bound_by(LONG_GRACE));
		assert_eq!(left.mark.as_deref(), Some("term\n"), "{script}");
		assert_eq!(left.run.finished.outcome, TaskOutcome::Passed, "{script}");
		assert!(is_told(&left), "{script}");
		assert!(left.is_gone(), "{script}");
	}
}

#[test]
fn leftover_with_a_closed_output_gets_its_time_to_tidy() {
	assert_stopped_politely(CLOSED);
}

#[test]
fn leftover_that_holds_the_output_is_stopped_at_once_and_gets_its_time_to_tidy() {
	assert_stopped_politely(HELD);
}

#[test]
fn leftover_that_ignores_the_stop_is_killed_after_the_grace() {
	for (place, is_named) in PLACE_LIST {
		let script = daemon(place, IGNORES_THE_STOP, CLOSED);
		let left = left_by(&script, is_named, bound_by(SHORT_GRACE));
		assert!(left.elapsed >= SHORT_GRACE, "{script}");
		assert!(is_told(&left), "{script}");
		assert!(left.is_gone(), "{script}");
	}
}

#[test]
fn process_in_its_grace_at_a_stop_is_no_leftover() {
	for (place, is_named) in PLACE_LIST {
		let script = format!(
			"{daemon}\necho up; exec sleep 100",
			daemon = daemon(place, TELLS_THE_STOP, CLOSED)
		);
		let up = Notify::new();
		let line = |_: &ChildLine| up.notify_one();
		let bound = RunBound {
			hook: RunHook {
				line: &line,
				..RunHook::default()
			},
			stopped: Some(Box::pin(up.notified())),
			..bound_by(LONG_GRACE)
		};
		let left = left_by(&script, is_named, bound);
		assert_eq!(left.run.stop, Some(RunStop::Stopped), "{script}");
		assert_eq!(left.run.leftover_list, [], "{script}");
		assert!(left.is_gone(), "{script}");
	}
}
