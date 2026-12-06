use serde_json::json;

use super::pick;
use crate::event::{RunScope, TaskOutcome};
use crate::label;
use crate::run_dir::RunSummary;
use crate::test_support::shown::{markup, plain};

const NAME: &str = "2026-10-26T11:31:28+01:00_doctor_4242";

fn summary(outcome: Option<TaskOutcome>) -> RunSummary {
	RunSummary {
		duration_ms: outcome.map(|_| 1250),
		name: NAME.to_owned(),
		outcome,
		process: label!("doctor"),
		scope: Some(RunScope {
			label: "demo-1".to_owned(),
			path: "/home/demo/dev/demo-1".to_owned(),
		}),
	}
}

#[test]
fn pick_run_is_the_terminal_run_line() {
	assert_eq!(
		plain(pick::run(&summary(Some(TaskOutcome::Passed)))),
		format!("OK   {NAME}\tdemo-1\t1s 250ms")
	);
	assert_eq!(
		plain(pick::run(&summary(None))),
		format!("RUN  {NAME}\tdemo-1")
	);
}

#[test]
fn pick_run_is_one_fragment() {
	assert_eq!(
		markup(pick::run(&summary(None))),
		format!("{{pick.run}}RUN  {NAME}\tdemo-1{{/}}")
	);
}

#[test]
fn pick_run_value_is_the_run_summary() {
	assert_eq!(
		pick::run(&summary(None)).value(),
		&json!({
			"duration_ms": null,
			"name": NAME,
			"outcome": null,
			"process": "doctor",
			"scope": {"label": "demo-1", "path": "/home/demo/dev/demo-1"},
		})
	);
}
