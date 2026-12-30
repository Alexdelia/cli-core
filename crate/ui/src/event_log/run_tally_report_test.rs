#![cfg(feature = "report")]

use jiff::Timestamp;

use crate::event::{Event, ReportRowId, TaskId, TaskOutcome};
use crate::report::ReportOutcome;

use super::run_tally::RunTally;

const fn id(index: u32) -> ReportRowId {
	ReportRowId(TaskId(index))
}

#[test]
fn report_tally_counts_executed_rows_only_and_tracks_failed() {
	let mut tally = RunTally::report();
	tally.report_waiting(id(0));
	tally.report_started(id(0), Timestamp::UNIX_EPOCH);
	tally.report_finished(id(0), ReportOutcome::Passed);
	tally.report_waiting(id(1));
	tally.report_finished(id(1), ReportOutcome::Failed);
	tally.report_waiting(id(2));
	tally.report_finished(id(2), ReportOutcome::Cached);
	tally.report_waiting(id(3));
	tally.report_finished(id(3), ReportOutcome::Skipped);
	let outcome = tally.outcome(false);
	assert_eq!(outcome, TaskOutcome::Failed);
	assert_eq!(
		tally.summary(outcome, 9),
		Event::Summary {
			cached: Some(1),
			duration_ms: 9,
			failed: Some(1),
			outcome: TaskOutcome::Failed,
			passed: 1,
			skipped: Some(1),
			total: 2,
			waiting: 0,
		}
	);
}

#[test]
fn report_tally_forced_failure_keeps_zero_failed_count() {
	let mut tally = RunTally::report();
	tally.report_waiting(id(0));
	tally.report_finished(id(0), ReportOutcome::Cached);
	let outcome = tally.outcome(true);
	assert_eq!(
		tally.summary(outcome, 3),
		Event::Summary {
			cached: Some(1),
			duration_ms: 3,
			failed: Some(0),
			outcome: TaskOutcome::Failed,
			passed: 0,
			skipped: Some(0),
			total: 0,
			waiting: 0,
		}
	);
}

#[test]
fn non_report_tally_keeps_old_counts_and_omits_failed_count() {
	let mut tally = RunTally::default();
	tally.start(TaskId(0), Timestamp::UNIX_EPOCH);
	assert!(tally.stop(TaskId(0)));
	tally.count(TaskOutcome::Passed);
	let outcome = tally.outcome(false);
	assert_eq!(
		tally.summary(outcome, 4),
		Event::Summary {
			cached: None,
			duration_ms: 4,
			failed: None,
			outcome: TaskOutcome::Passed,
			passed: 1,
			skipped: None,
			total: 1,
			waiting: 0,
		}
	);
}

#[test]
fn report_tally_ignores_trace_tasks_in_counts() {
	let mut tally = RunTally::report();
	tally.start(TaskId(10), Timestamp::UNIX_EPOCH);
	assert!(tally.stop(TaskId(10)));
	tally.count(TaskOutcome::Failed);
	let outcome = tally.outcome(false);
	assert_eq!(
		tally.summary(outcome, 1),
		Event::Summary {
			cached: Some(0),
			duration_ms: 1,
			failed: Some(0),
			outcome: TaskOutcome::Passed,
			passed: 0,
			skipped: Some(0),
			total: 0,
			waiting: 0,
		}
	);
}

#[test]
fn open_report_rows_are_taken_for_close() {
	let mut tally = RunTally::report();
	tally.report_waiting(id(0));
	tally.report_waiting(id(1));
	tally.report_started(id(1), Timestamp::UNIX_EPOCH);
	tally.report_started(id(2), Timestamp::UNIX_EPOCH);
	tally.report_finished(id(0), ReportOutcome::Passed);
	assert_eq!(tally.take_report_open(), vec![id(1), id(2)]);
	assert_eq!(tally.take_report_open(), Vec::<ReportRowId>::new());
}

#[test]
fn run_that_left_a_row_waiting_has_not_passed() {
	let mut tally = RunTally::report();
	tally.report_waiting(id(0));
	tally.report_finished(id(0), ReportOutcome::Waiting);
	let outcome = tally.outcome(false);
	assert_eq!(
		tally.summary(outcome, 3),
		Event::Summary {
			cached: Some(0),
			duration_ms: 3,
			failed: Some(0),
			outcome: TaskOutcome::Failed,
			passed: 0,
			skipped: Some(0),
			total: 0,
			waiting: 1,
		}
	);
}
