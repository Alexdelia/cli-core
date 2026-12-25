#![cfg(feature = "report")]

use std::thread;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use ui::test_support::run_input::at;
use ui::{Event, ReportOutcome, label, prose};

use super::report_row_handle::ReportRowHandle;
use crate::test_support::paused_session::paused_report_session;
use crate::test_support::scripted_runner::ScriptedRunner;

const fn shared<T>(value: &T) -> &T
where
	T: Send + Sync,
{
	value
}

const fn shorter<'short, 'long>(
	row: &'short ReportRowHandle<'long>,
) -> &'short ReportRowHandle<'short>
where
	'long: 'short,
{
	row
}

#[test]
fn row_handle_is_covariant_and_reports_from_another_thread() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let row = session.report_row(label!("typos")).unwrap();
		thread::scope(|scope| {
			let borrowed = shorter(shared(&row));
			let _reporter = scope.spawn(move || {
				borrowed.started();
				borrowed.warn(prose!("slow"));
			});
		});
		row.finished(ReportOutcome::Passed, Duration::ZERO);
	});
	let event_list: Vec<&Event> = run
		.record_list
		.iter()
		.map(|record| &record.event)
		.skip(2)
		.take(2)
		.collect();
	assert_eq!(
		event_list,
		[
			&Event::ReportRowStarted {
				label: label!("typos"),
			},
			&Event::Warn(prose!("slow").into()),
		]
	);
}

#[test]
fn row_started_twice_is_counted_once() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let row = session.report_row(label!("typos")).unwrap();
		row.started();
		row.started();
		row.waiting();
		SystemClock::at(at(0)).sleep(Duration::from_secs(3)).await;
		row.finished(ReportOutcome::Skipped, Duration::ZERO);
	});
	assert!(
		run.record_list
			.iter()
			.all(|record| record.event != Event::Tick)
	);
}
