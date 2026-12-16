#![cfg(feature = "report")]

use std::cell::RefCell;
use std::time::Duration;

use ui::test_support::captured_on::captured_on;
use ui::test_support::recorded::event_list;
use ui::{
	Event, OutputOption, ReportConfig, ReportDetailBlock, ReportOutcome, ReportProgress,
	ReportRate, TaskId, Terminal, label, resource,
};

use crate::test_support::sandbox::Sandbox;
use crate::{Exit, opened_report_session_run, report_session_run};

fn assert_report_log(event_list: &[Event]) {
	assert!(matches!(
		&event_list[0],
		Event::RunStarted(header) if header.report_mode
	));
	assert!(event_list.iter().any(|event| matches!(
		event,
		Event::ReportRowFinished {
			outcome: ReportOutcome::Passed,
			duration_ms: 7
		}
	)));
	let summary = event_list.iter().find_map(|event| {
		if let &Event::Summary {
			duration_ms,
			failed,
			outcome,
			passed,
			total,
		} = event
		{
			Some((duration_ms, failed, outcome, passed, total))
		} else {
			None
		}
	});
	assert_eq!(
		summary.map(|(_duration, failed, outcome, passed, total)| {
			(failed, outcome, passed, total)
		}),
		Some((Some(0), ui::TaskOutcome::Passed, 1, 1))
	);
}

#[test]
fn report_session_run_records_report_rows_and_summary_failed_count() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let exit = report_session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		ReportConfig::default(),
		async |session| {
			let row = session.report_row(label!("typos")).unwrap();
			row.waiting();
			row.started();
			row.finished(ReportOutcome::Passed, Duration::from_millis(7));
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::Ok);
	let printed = captured.out.text().unwrap();
	assert!(printed.contains("OK typos 7ms"), "{printed:?}");
	assert!(printed.contains("OK 1|0/1"), "{printed:?}");
	let event_list = event_list(&sandbox.latest_run()).unwrap();
	assert_report_log(&event_list);
}

#[test]
fn opened_report_session_run_announces_the_run_and_uses_report_session() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let announced = RefCell::new(Vec::new());
	let exit = opened_report_session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		ReportConfig::default(),
		&|opened| announced.borrow_mut().push(opened.clone()),
		async |session, _opened| {
			let row = session.report_row(label!("clippy")).unwrap();
			row.waiting();
			row.finished(ReportOutcome::Skipped, Duration::ZERO);
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(announced.into_inner().len(), 1);
	let event_list = event_list(&sandbox.latest_run()).unwrap();
	let finished_list: Vec<(ReportOutcome, u64)> = event_list
		.iter()
		.filter_map(|event| {
			if let &Event::ReportRowFinished {
				duration_ms,
				outcome,
			} = event
			{
				Some((outcome, duration_ms))
			} else {
				None
			}
		})
		.collect();
	assert_eq!(finished_list, [(ReportOutcome::Skipped, 0)]);
}

#[test]
fn report_session_run_ids_include_journal_tasks() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let exit = report_session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		ReportConfig::default(),
		async |session| {
			let row = session.report_row(label!("typos")).unwrap();
			assert_eq!(row.id().0, TaskId(0));
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::Ok);
}

#[test]
fn report_session_run_records_progress_and_detail_for_a_row() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let exit = report_session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		ReportConfig::default(),
		async |session| {
			let row = session.report_row(label!("api-test")).unwrap();
			row.waiting();
			let progress = ReportProgress {
				active_row_list: Vec::new(),
				elapsed: Duration::from_secs(1),
				eta: None,
				failed: 0,
				finished: 0,
				rate: Some(ReportRate::new(0.0, "tests/s")),
				total: 1,
				wait_row_list: Vec::new(),
			};
			let block =
				ReportDetailBlock::new(resource::label(label!("api-test")), None, vec![Vec::new()]);
			row.progress(progress);
			row.detail(block);
			row.finished(ReportOutcome::Passed, Duration::from_millis(7));
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::Ok);
	let event_list = event_list(&sandbox.latest_run()).unwrap();
	let progress_count = event_list
		.iter()
		.filter(|event| {
			matches!(
				event,
				Event::ReportProgress {
					progress: _progress
				}
			)
		})
		.count();
	let detail_count = event_list
		.iter()
		.filter(|event| matches!(event, Event::ReportDetail { block: _block }))
		.count();
	assert_eq!(progress_count, 1);
	assert_eq!(detail_count, 1);
	assert_report_log(&event_list);
}
