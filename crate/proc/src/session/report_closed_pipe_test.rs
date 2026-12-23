#![cfg(feature = "report")]

use std::time::Duration;

use clock::{Clock as _, SystemClock};
use ui::test_support::failing_writer::FailingWriter;
use ui::test_support::run_input::at;
use ui::{ReportOutcome, TaskOutcome, label};

use crate::test_support::paused_report::paused_report_through;
use crate::test_support::scripted_runner::ScriptedRunner;

const VERDICT: u8 = 3;

fn run_through_closed_pipe(accepted_byte_count: usize, outcome: ReportOutcome) -> TaskOutcome {
	let runner = ScriptedRunner::default();
	let out = Box::new(FailingWriter::after_byte(accepted_byte_count));
	let closed = paused_report_through(&runner, out, async |session| {
		let first = session.report_row(label!("typos")).unwrap();
		let second = session.report_row(label!("clippy")).unwrap();
		first.finished(ReportOutcome::Passed, Duration::from_millis(2));
		session.flushed().await;
		SystemClock::at(at(0)).sleep(Duration::from_secs(1)).await;
		session.proceed().unwrap();
		second.finished(outcome, Duration::from_millis(4));
		VERDICT
	});
	assert_eq!(closed.run.end.value, VERDICT);
	assert_eq!(closed.run.end.interrupt, None);
	assert!(closed.run_log.contains("OK typos 2ms"));
	assert!(closed.run_log.contains("clippy 4ms"));
	closed.run.end.outcome
}

#[test]
fn closed_pipe_keeps_the_verdict_and_never_cancels_the_body() {
	for accepted_byte_count in [0, 5] {
		assert_eq!(
			run_through_closed_pipe(accepted_byte_count, ReportOutcome::Passed),
			TaskOutcome::Passed
		);
		assert_eq!(
			run_through_closed_pipe(accepted_byte_count, ReportOutcome::Failed),
			TaskOutcome::Failed
		);
	}
}
