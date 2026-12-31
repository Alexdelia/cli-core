use super::decode;
#[cfg(feature = "report")]
use super::{Event, Record, ReportRowId, RunHeader, TaskId, TaskOutcome, encode};
#[cfg(feature = "report")]
use crate::label;
#[cfg(feature = "report")]
use crate::resource;
#[cfg(feature = "report")]
use crate::{ReportDetailBlock, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate};
#[cfg(feature = "report")]
use jiff::Timestamp;
#[cfg(feature = "report")]
use std::time::Duration;

#[cfg(feature = "report")]
const OLD_HEADER: &str = r#"{"at":"1970-01-01T00:00:00Z","event":{"run_started":{"argv":[],"cwd":"/","pid":1,"process":"doctor","schema":3,"size":null,"version":"0"}},"seq":0,"task":null}"#;

const REPORT_HEADER: &str = r#"{"at":"1970-01-01T00:00:00Z","event":{"run_started":{"argv":[],"cwd":"/","pid":1,"process":"doctor","report_mode":true,"schema":3,"size":null,"version":"0"}},"seq":0,"task":null}"#;

const REPORT_ROW_WAITING: &str = r#"{"at":"1970-01-01T00:00:00Z","event":{"report_row_waiting":{"label":"typos"}},"seq":6,"task":0}"#;

#[cfg(not(feature = "report"))]
#[test]
fn report_header_is_refused_without_report_feature() {
	let error = decode(REPORT_HEADER).unwrap_err();
	assert!(error.to_string().contains("report"), "{error}");
}

#[cfg(not(feature = "report"))]
#[test]
fn report_row_record_is_refused_without_report_feature() {
	drop(decode(REPORT_ROW_WAITING).unwrap_err());
}

#[cfg(feature = "report")]
fn header(report_mode: bool) -> Record {
	Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::RunStarted(RunHeader {
			argv: Vec::new(),
			cwd: "/".to_owned(),
			pid: 1,
			process: label!("doctor"),
			report_mode,
			schema: 3,
			scope: None,
			size: None,
			version: "0".to_owned(),
		}),
		seq: 0,
		task: None,
	}
}

#[cfg(feature = "report")]
#[test]
fn old_schema_three_log_decodes_without_report_mode() {
	let record = decode(OLD_HEADER).unwrap();
	assert_eq!(record, header(false));
	assert_eq!(encode(&record), OLD_HEADER);
}

#[cfg(feature = "report")]
#[test]
fn report_header_roundtrips_with_report_mode() {
	let record = decode(REPORT_HEADER).unwrap();
	assert_eq!(record, header(true));
	assert_eq!(encode(&record), REPORT_HEADER);
}

#[cfg(feature = "report")]
#[test]
fn report_row_events_roundtrip_with_their_task() {
	let record_list = [
		(
			REPORT_ROW_WAITING,
			Event::ReportRowWaiting {
				label: label!("typos"),
			},
		),
		(
			r#"{"at":"1970-01-01T00:00:00Z","event":{"report_row_started":{"label":"typos"}},"seq":7,"task":0}"#,
			Event::ReportRowStarted {
				label: label!("typos"),
			},
		),
		(
			r#"{"at":"1970-01-01T00:00:00Z","event":{"report_row_finished":{"duration_ms":511,"outcome":"passed"}},"seq":8,"task":0}"#,
			Event::ReportRowFinished {
				duration_ms: 511,
				outcome: ReportOutcome::Passed,
			},
		),
		(
			r#"{"at":"1970-01-01T00:00:00Z","event":{"report_log_pointer":{"path":"/run/t.log"}},"seq":9,"task":0}"#,
			Event::ReportLogPointer {
				path: "/run/t.log".to_owned(),
			},
		),
	];
	for (line, event) in record_list {
		let record = decode(line).unwrap();
		assert_eq!(record.event, event);
		assert_eq!(record.task, Some(TaskId(0)));
		assert_eq!(encode(&record), line);
	}
}

#[cfg(feature = "report")]
#[test]
fn report_row_id_wraps_a_task_id() {
	let id = ReportRowId(TaskId(3));
	assert_eq!(id.0, TaskId(3));
}

#[cfg(feature = "report")]
#[test]
fn report_summary_counts_roundtrip_as_optional() {
	let report = Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::Summary {
			cached: Some(58),
			duration_ms: 1,
			failed: Some(1),
			outcome: TaskOutcome::Failed,
			passed: 0,
			skipped: Some(1),
			total: 0,
			waiting: 0,
		},
		seq: 4,
		task: None,
	};
	let line = encode(&report);
	assert!(line.contains(r#""failed":1"#), "{line}");
	assert!(line.contains(r#""cached":58"#), "{line}");
	assert!(line.contains(r#""skipped":1"#), "{line}");
	assert_eq!(decode(&line).unwrap(), report);
	let old = decode(
		r#"{"at":"1970-01-01T00:00:00Z","event":{"summary":{"duration_ms":1,"outcome":"failed","passed":0,"total":0}},"seq":4,"task":null}"#,
	)
	.unwrap();
	assert_eq!(
		old.event,
		Event::Summary {
			cached: None,
			duration_ms: 1,
			failed: None,
			outcome: TaskOutcome::Failed,
			passed: 0,
			skipped: None,
			total: 0,
			waiting: 0,
		}
	);
}

#[cfg(feature = "report")]
fn progress_snapshot() -> ReportProgress {
	ReportProgress {
		active_row_list: vec![ReportProgressRow::active(
			resource::label(label!("batch")),
			Some(1),
			Some(2),
			Duration::from_secs(3),
		)],
		elapsed: Duration::from_secs(4),
		eta: Some(Duration::from_secs(5)),
		failed: 1,
		finished: 3,
		rate: Some(ReportRate::new(1.5, "tests/s")),
		total: 10,
		wait_row_list: vec![ReportProgressRow::waiting(
			resource::label(label!("database")),
			Duration::from_secs(1),
		)],
	}
}

#[cfg(feature = "report")]
fn detail_block() -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(label!("patient::create_test")),
		Some("backend/test.rs:42:5".to_owned()),
		vec![vec![resource::label(label!("failed"))]],
	)
}

#[cfg(feature = "report")]
#[test]
fn report_progress_and_detail_roundtrip_with_row_task() {
	let progress = Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::ReportProgress {
			progress: progress_snapshot(),
		},
		seq: 3,
		task: Some(TaskId(2)),
	};
	let detail = Record {
		at: Timestamp::UNIX_EPOCH,
		event: Event::ReportDetail {
			block: detail_block(),
		},
		seq: 4,
		task: Some(TaskId(2)),
	};
	let progress_line = encode(&progress);
	assert!(
		progress_line.contains(r#""report_progress""#),
		"{progress_line}"
	);
	let detail_line = encode(&detail);
	assert!(detail_line.contains(r#""report_detail""#), "{detail_line}");
	assert_eq!(decode(&progress_line).unwrap(), progress);
	assert_eq!(decode(&detail_line).unwrap(), detail);
	assert_eq!(progress.task, Some(TaskId(2)));
	assert_eq!(detail.task, Some(TaskId(2)));
}

#[cfg(feature = "report")]
#[test]
fn old_report_records_still_decode_without_progress_or_detail() {
	let record = decode(REPORT_ROW_WAITING).unwrap();
	assert_eq!(
		record.event,
		Event::ReportRowWaiting {
			label: label!("typos")
		}
	);
}

#[cfg(feature = "report")]
#[test]
fn waiting_count_is_written_only_when_something_waits() {
	for (waiting, field) in [(0, ""), (2, r#","waiting":2"#)] {
		let line = format!(
			r#"{{"at":"1970-01-01T00:00:00Z","event":{{"summary":{{"duration_ms":1,"outcome":"failed","passed":0,"total":0{field}}}}},"seq":4,"task":null}}"#
		);
		let record = decode(&line).unwrap();
		assert!(
			matches!(record.event, Event::Summary { waiting: told, .. } if told == waiting),
			"{line}"
		);
		assert_eq!(encode(&record), line);
	}
}
