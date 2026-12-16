use std::path::PathBuf;

use super::block::LineShapes;
use super::live::{ActiveLine, active_line_list};
use super::state::{Change, ReportState};
use crate::event::{Record, TaskOutcome};
use crate::layout::LineShape;
use crate::projection::RunState;
use crate::report::{ReportConfig, ReportOutcome};
use crate::test_support::report;
use crate::test_support::script;

fn shapes() -> LineShapes {
	LineShapes {
		diagnostic: LineShape::Log,
		main: LineShape::Log,
	}
}

fn feed(report_state: &mut ReportState, run_state: &mut RunState, record: &Record) {
	let _observed = run_state.observe(record);
	let _change = report_state.process(record, run_state, shapes(), false);
}

#[test]
fn default_hides_trace_tasks_from_live_active_lines() {
	let mut report_state = ReportState::new(ReportConfig::default());
	let mut run_state = RunState::new(PathBuf::from("/run"));
	let record_list = [
		report::report_run_started(Some((6, 80))),
		report::trace_started(10, "build"),
		report::row_waiting(1, "typos"),
	];
	for record in &record_list {
		feed(&mut report_state, &mut run_state, record);
	}
	let active = active_line_list(&report_state, &run_state);
	assert_eq!(active.len(), 1);
	assert!(matches!(
		&active[0],
		ActiveLine::RowWaiting { label } if label.as_str() == "typos"
	));
	assert!(!report_state.row_map.is_empty());
	let finished = report::row_finished(1, ReportOutcome::Passed, 4);
	let _finished_observed = run_state.observe(&finished);
	assert!(matches!(
		report_state.process(&finished, &run_state, shapes(), false),
		Change::Permanent(_)
	));
	assert!(report_state.row_map.is_empty());
}

#[test]
fn verbose_tracks_trace_activation_order_and_finish_removes_it() {
	let config = ReportConfig {
		all: false,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 32,
		verbose: true,
	};
	let mut report_state = ReportState::new(config);
	let mut run_state = RunState::new(PathBuf::from("/run"));
	let record_list = [
		report::report_run_started(Some((6, 80))),
		report::row_waiting(1, "first"),
		report::trace_started_with(10, "build", &["cargo", "build"]),
		report::row_waiting(2, "second"),
		report::row_started(2, "second"),
	];
	for record in &record_list {
		feed(&mut report_state, &mut run_state, record);
	}
	let active = active_line_list(&report_state, &run_state);
	assert_eq!(active.len(), 3);
	assert!(matches!(&active[0], ActiveLine::RowWaiting { label } if label.as_str() == "first"));
	assert!(matches!(
		&active[1],
		ActiveLine::Trace {
			command: _command,
			elapsed: _elapsed,
			label
		} if label.as_str() == "build"
	));
	assert!(matches!(
		&active[2],
		ActiveLine::RowRunning { elapsed: _elapsed, label } if label.as_str() == "second"
	));
	let finished = report::trace_finished(10, TaskOutcome::Passed, 5);
	let _finished_observed = run_state.observe(&finished);
	let change = report_state.process(&finished, &run_state, shapes(), false);
	assert!(matches!(change, Change::Permanent(_)));
	let remaining = active_line_list(&report_state, &run_state);
	assert_eq!(remaining.len(), 2);
	assert!(remaining.iter().all(|line| !matches!(
		line,
		ActiveLine::Trace {
			command: _command,
			elapsed: _elapsed,
			label: _label,
		}
	)));
}

#[test]
fn attachment_and_non_matching_events_produce_no_direct_output() {
	let mut report_state = ReportState::new(ReportConfig::default());
	let mut run_state = RunState::new(PathBuf::from("/run"));
	let waiting = report::row_waiting(1, "typos");
	let _waiting_observed = run_state.observe(&waiting);
	assert!(matches!(
		report_state.process(&waiting, &run_state, shapes(), false),
		Change::Redraw
	));
	let record_list = [
		report::row_warn(1, "slow"),
		report::row_error(1, "bad"),
		report::row_log_pointer(1, "/run/t.log"),
		report::row_info(1, Vec::new()),
		report::trace_started(10, "build"),
		report::trace_finished(10, TaskOutcome::Passed, 2),
		script::output(10, "hidden"),
	];
	for record in &record_list {
		let _observed = run_state.observe(record);
		assert!(matches!(
			report_state.process(record, &run_state, shapes(), false),
			Change::None
		));
	}
	let run_started = report::report_run_started(Some((4, 40)));
	let _started_observed = run_state.observe(&run_started);
	assert!(matches!(
		report_state.process(&run_started, &run_state, shapes(), false),
		Change::None
	));
}
