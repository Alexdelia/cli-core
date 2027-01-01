use std::time::Duration;

use proc::{RunBound, RunHook, RunStop};
use tokio::sync::Notify;
use ui::{ChildLine, TaskOutcome};

use crate::left_daemon::{LeftDaemon, left_by};

const CLOSED: &str = ">/dev/null 2>&1";
const ENDS_AT_THE_STOP: &str = "echo up; exec sleep 100";
const HELD: &str = "";
const IGNORES_THE_STOP: &str = "";
const LONG_GRACE: Duration = Duration::from_mins(1);
const PLACE_LIST: [(&str, bool); 3] = [("", false), ("set -m;", false), ("setsid", true)];
const SHORT_GRACE: Duration = Duration::from_millis(200);
const TELLS_LATE: &str = r#"(sleep 0.1; echo late >>\"$MARK_FILE\") & exit"#;
const TELLS_THE_STOP: &str = r#"sleep 0.1; echo term >>\"$MARK_FILE\"; exit"#;
const WAITS_FOR_THE_DAEMON: &str =
	"trap '' TERM; echo up; until [ -s \"$MARK_FILE\" ] || ((SECONDS >= 30)); do sleep 0.01; done";

fn bound_by(grace: Duration) -> RunBound<'static> {
	RunBound {
		grace: Some(grace),
		..RunBound::default()
	}
}

fn daemon(place: &str, on_stop: &str, output: &str) -> String {
	format!(
		r#"({place} bash -c 'trap "{on_stop}" TERM; echo $$ >"$DAEMON_FILE"; while ((SECONDS < 30)); do sleep 0.01; done' {output} &)
until [ -s "$DAEMON_FILE" ] || ((SECONDS >= 30)); do sleep 0.01; done"#
	)
}

fn is_told(left: &LeftDaemon) -> bool {
	left.run
		.leftover_list
		.iter()
		.any(|leftover| leftover.pid == left.pid && leftover.name == "bash")
}

fn stopped_beside(daemon: &str, is_named: bool, leader: &str) -> LeftDaemon {
	let script = format!("{daemon}\n{leader}");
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
	left_by(&script, is_named, bound)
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
fn process_beside_a_stopped_command_gets_its_time_to_tidy_and_is_no_leftover() {
	for output in [CLOSED, HELD] {
		for (place, is_named) in PLACE_LIST {
			let script = daemon(place, TELLS_THE_STOP, output);
			let left = stopped_beside(&script, is_named, ENDS_AT_THE_STOP);
			assert_eq!(left.mark.as_deref(), Some("term\n"), "{script}");
			assert_eq!(left.run.stop, Some(RunStop::Stopped), "{script}");
			assert_eq!(left.run.leftover_list, [], "{script}");
			assert!(left.is_gone(), "{script}");
		}
	}
}

#[test]
fn process_started_while_a_leftover_tidies_up_gets_the_rest_of_the_grace() {
	for (place, is_named) in PLACE_LIST {
		let script = daemon(place, TELLS_LATE, CLOSED);
		let left = left_by(&script, is_named, bound_by(LONG_GRACE));
		assert_eq!(left.mark.as_deref(), Some("late\n"), "{script}");
		let stopped = stopped_beside(&script, is_named, ENDS_AT_THE_STOP);
		assert_eq!(stopped.mark.as_deref(), Some("late\n"), "{script}");
	}
}

#[test]
fn process_beside_a_stopped_command_is_stopped_with_it_and_not_after_it() {
	let left = stopped_beside(
		&daemon("set -m;", TELLS_THE_STOP, CLOSED),
		false,
		WAITS_FOR_THE_DAEMON,
	);
	assert_eq!(left.mark.as_deref(), Some("term\n"));
	assert_eq!(left.run.stop, Some(RunStop::Stopped));
}
