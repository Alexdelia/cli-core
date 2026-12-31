#![cfg(feature = "report")]

use std::path::Path;
use std::time::Duration;

use ui::{
	Event, ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate,
	ReportRowId, TaskId, TaskOutcome, TransformId, label, prose, resource,
};

use crate::error::ProcError;
use crate::test_support::paused_session::{paused_report_session, paused_session};
use crate::test_support::scripted_runner::ScriptedRunner;

fn report_summary(failed: Option<u64>, outcome: TaskOutcome, passed: u64, total: u64) -> Event {
	Event::Summary {
		cached: Some(0),
		duration_ms: 0,
		failed,
		outcome,
		passed,
		skipped: Some(0),
		total,
		waiting: 0,
	}
}

#[test]
fn report_row_records_ordered_lifecycle_events() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let row = session.report_row(label!("clippy")).unwrap();
		assert_eq!(row.id(), ReportRowId(TaskId(0)));
		row.waiting();
		row.started();
		row.finished(ReportOutcome::Passed, Duration::from_millis(12));
	});
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
	assert!(matches!(
		&run.record_list[0].event,
		Event::RunStarted(header) if header.report_mode
	));
	let event_list: Vec<(Option<TaskId>, Event)> = run
		.record_list
		.iter()
		.skip(1)
		.map(|record| (record.task, record.event.clone()))
		.collect();
	assert_eq!(
		event_list,
		[
			(
				Some(TaskId(0)),
				Event::ReportRowWaiting {
					label: label!("clippy")
				}
			),
			(
				Some(TaskId(0)),
				Event::ReportRowStarted {
					label: label!("clippy")
				}
			),
			(
				Some(TaskId(0)),
				Event::ReportRowFinished {
					duration_ms: 12,
					outcome: ReportOutcome::Passed
				}
			),
			(None, report_summary(Some(0), TaskOutcome::Passed, 1, 1)),
		]
	);
}

#[test]
fn report_rows_finish_independently_in_finish_order() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let first = session.report_row(label!("typos")).unwrap();
		let second = session.report_row(label!("clippy")).unwrap();
		assert_eq!(first.id(), ReportRowId(TaskId(0)));
		assert_eq!(second.id(), ReportRowId(TaskId(1)));
		first.waiting();
		first.started();
		second.waiting();
		second.started();
		second.finished(ReportOutcome::Passed, Duration::from_millis(2));
		first.finished(ReportOutcome::Failed, Duration::from_millis(4));
	});
	let finished_list: Vec<(Option<TaskId>, u64, ReportOutcome)> = run
		.record_list
		.iter()
		.filter_map(|record| {
			if let &Event::ReportRowFinished {
				duration_ms,
				outcome,
			} = &record.event
			{
				Some((record.task, duration_ms, outcome))
			} else {
				None
			}
		})
		.collect();
	assert_eq!(
		finished_list,
		[
			(Some(TaskId(1)), 2, ReportOutcome::Passed),
			(Some(TaskId(0)), 4, ReportOutcome::Failed),
		]
	);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}

#[test]
fn row_targeted_notices_and_log_pointer_attach_to_the_row_task() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let row = session.report_row(label!("typos")).unwrap();
		row.waiting();
		let id = row.id();
		session.report_warn(id, prose!("slow"));
		session.report_error(id, prose!("bad"));
		session.report_info(id, vec![resource::label(label!("detail"))]);
		session.report_log_pointer(id, Path::new("/run/t.log"));
		row.finished(ReportOutcome::Failed, Duration::from_millis(3));
	});
	let attached: Vec<&Event> = run
		.record_list
		.iter()
		.filter(|record| record.task == Some(TaskId(0)))
		.map(|record| &record.event)
		.collect();
	assert!(matches!(attached[1], Event::Warn(_)), "{attached:?}");
	assert!(matches!(attached[2], Event::Error(_)), "{attached:?}");
	assert!(matches!(attached[3], Event::Info(_)), "{attached:?}");
	assert_eq!(
		attached[4],
		&Event::ReportLogPointer {
			path: "/run/t.log".to_owned()
		}
	);
	assert_eq!(
		run.record_list.last().map(|record| &record.event),
		Some(&report_summary(Some(1), TaskOutcome::Failed, 0, 1))
	);
}

#[test]
fn trace_task_interleaves_without_sharing_or_counting_the_row() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let row = session.report_row(label!("typos")).unwrap();
		row.waiting();
		let task = session.task(label!("node"), None).unwrap();
		assert_ne!(task.id(), row.id().0);
		assert_eq!(task.finish(TaskOutcome::Passed), TaskId(1));
		row.started();
		row.finished(ReportOutcome::Passed, Duration::from_millis(5));
	});
	assert!(run.record_list.iter().any(|record| {
		record.event
			== Event::TaskStarted {
				command: None,
				invocation: None,
				label: label!("node"),
				transform: vec![TransformId::Default],
			}
	}));
	assert_eq!(
		run.record_list.last().map(|record| &record.event),
		Some(&report_summary(Some(0), TaskOutcome::Passed, 1, 1))
	);
}

#[test]
fn report_row_on_a_default_session_is_report_mode_required() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let row = session.report_row(label!("typos"));
		assert!(matches!(row, Err(ProcError::ReportModeRequired)));
	});
	assert_eq!(run.end.value, ());
}

fn progress_snapshot(finished: u64) -> ReportProgress {
	ReportProgress {
		active_row_list: vec![ReportProgressRow::active(
			resource::label(label!("batch")),
			Some(finished),
			Some(2),
			Duration::from_secs(1),
		)],
		elapsed: Duration::from_secs(2),
		eta: None,
		failed: 0,
		finished,
		rate: Some(ReportRate::new(0.5, "tests/s")),
		total: 4,
		wait_row_list: vec![ReportProgressRow::waiting(
			resource::label(label!("database")),
			Duration::from_secs(1),
		)],
	}
}

fn detail_block(name: &str) -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(label!("patient")),
		Some(format!("backend/{name}.rs:1:2")),
		vec![vec![resource::label(label!("failed"))]],
	)
}

#[test]
fn report_row_handle_and_session_emit_progress_and_detail_in_order() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let row = session.report_row(label!("api-test")).unwrap();
		let id = row.id();
		row.waiting();
		row.progress(progress_snapshot(1));
		row.detail(detail_block("first"));
		session.report_progress(id, progress_snapshot(2)).unwrap();
		session.report_detail(id, detail_block("second")).unwrap();
		row.started();
		row.finished(ReportOutcome::Failed, Duration::from_millis(9));
	});
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	let attached: Vec<&Event> = run
		.record_list
		.iter()
		.filter(|record| record.task == Some(TaskId(0)))
		.map(|record| &record.event)
		.collect();
	assert_eq!(
		attached,
		[
			&Event::ReportRowWaiting {
				label: label!("api-test"),
			},
			&Event::ReportProgress {
				progress: progress_snapshot(1),
			},
			&Event::ReportDetail {
				block: detail_block("first"),
			},
			&Event::ReportProgress {
				progress: progress_snapshot(2),
			},
			&Event::ReportDetail {
				block: detail_block("second"),
			},
			&Event::ReportRowStarted {
				label: label!("api-test"),
			},
			&Event::ReportRowFinished {
				duration_ms: 9,
				outcome: ReportOutcome::Failed,
			},
		]
	);
}

#[test]
fn session_progress_and_detail_require_report_mode() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let id = ReportRowId(TaskId(0));
		assert!(matches!(
			session.report_progress(id, progress_snapshot(1)),
			Err(ProcError::ReportModeRequired)
		));
		assert!(matches!(
			session.report_detail(id, detail_block("first")),
			Err(ProcError::ReportModeRequired)
		));
	});
	assert_eq!(run.end.value, ());
	assert!(run.record_list.iter().all(|record| {
		!matches!(
			&record.event,
			Event::ReportProgress {
				progress: _progress
			}
		) && !matches!(&record.event, Event::ReportDetail { block: _block })
	}));
}
