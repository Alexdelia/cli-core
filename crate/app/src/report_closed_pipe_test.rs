#![cfg(feature = "report")]

use std::fs;
use std::time::Duration;

use ui::test_support::captured::{closed_stdout, failing};
use ui::{OutputOption, ReportConfig, ReportOutcome, Stdio, label};

use crate::test_support::sandbox::Sandbox;
use crate::{Exit, report_session_run};

fn reported(sandbox: &Sandbox, stdio: &mut Stdio, verdict: Exit) -> Exit {
	report_session_run(
		sandbox.context(stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		ReportConfig::default(),
		async |session| {
			let first = session.report_row(label!("typos")).unwrap();
			let second = session.report_row(label!("clippy")).unwrap();
			first.finished(ReportOutcome::Passed, Duration::from_millis(7));
			session.flushed().await;
			session.proceed().unwrap();
			second.finished(ReportOutcome::Passed, Duration::from_millis(8));
			verdict
		},
	)
}

#[test]
fn closed_stdout_exits_with_the_verdict_of_the_body() {
	for verdict in [Exit::Ok, Exit::Unavailable] {
		let sandbox = Sandbox::new().unwrap();
		let (mut stdio, err) = closed_stdout();
		assert_eq!(reported(&sandbox, &mut stdio, verdict), verdict);
		assert_eq!(err.text().unwrap(), "");
		let run_log = fs::read_to_string(sandbox.latest_run().join("run.log")).unwrap();
		assert!(run_log.contains("OK typos 7ms\n"), "{run_log:?}");
		assert!(run_log.contains("OK clippy 8ms\n"), "{run_log:?}");
	}
}

#[test]
fn stdout_closed_after_the_first_line_exits_with_the_verdict_of_the_body() {
	let sandbox = Sandbox::new().unwrap();
	let mut stdio = failing(Some("OK typos 7ms\n".len()), None);
	assert_eq!(reported(&sandbox, &mut stdio, Exit::Ok), Exit::Ok);
}
