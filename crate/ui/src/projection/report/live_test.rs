use std::path::PathBuf;
use std::time::Duration;

use super::block::LineShapes;
use super::state::ReportState;
use crate::core_theme::THEME;
use crate::event::{Record, TaskOutcome};
use crate::glyph::GlyphMode;
use crate::label;
use crate::layout::LineShape;
use crate::projection::RunState;
use crate::report::{ReportConfig, ReportOutcome, ReportProgress, ReportProgressRow, ReportRate};
use crate::resource;
use crate::serializer::Ansi;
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
fn live_lines_use_activation_order_clip_rows_and_elapsed() {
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
		report::report_run_started(Some((2, 80))),
		report::row_waiting(1, "first"),
		report::row_waiting(2, "second"),
		report::row_started(2, "second"),
		report::trace_started_with(10, "build", &["cargo", "build"]),
		script::timed(1000, script::run_tick()),
	];
	for record in &record_list {
		feed(&mut report_state, &mut run_state, record);
	}
	let serializer = Ansi::new(&THEME, GlyphMode::Ascii, false);
	let line_list = super::live::live_line_list(&report_state, &run_state, &serializer);
	assert_eq!(line_list, ["RUN second 1s", "RUN  build cargo build\t1s"]);
}

#[test]
fn waiting_rows_and_trace_finish_are_serialized() {
	let mut report_state = ReportState::new(ReportConfig::default());
	let mut run_state = RunState::new(PathBuf::from("/run"));
	let record_list = [
		report::report_run_started(Some((6, 80))),
		report::row_waiting(1, "typos"),
	];
	for record in &record_list {
		feed(&mut report_state, &mut run_state, record);
	}
	let serializer = Ansi::new(&THEME, GlyphMode::Ascii, false);
	assert_eq!(
		super::live::live_line_list(&report_state, &run_state, &serializer),
		["WAIT typos"]
	);
	let finish = report::trace_finished(10, TaskOutcome::Passed, 4);
	feed(&mut report_state, &mut run_state, &finish);
}

fn progress_snapshot() -> ReportProgress {
	ReportProgress {
		active_row_list: vec![
			ReportProgressRow::active(
				resource::label(label!("patient")),
				Some(3),
				Some(10),
				Duration::from_secs(2),
			),
			ReportProgressRow::active(
				resource::label(label!("build")),
				None,
				None,
				Duration::from_secs(1),
			),
		],
		elapsed: Duration::from_secs(92),
		eta: Some(Duration::from_secs(68)),
		failed: 2,
		finished: 412,
		rate: Some(ReportRate::new(4.5, "tests/s")),
		total: 1037,
		wait_row_list: vec![ReportProgressRow::waiting(
			resource::label(label!("database")),
			Duration::from_secs(1),
		)],
	}
}

#[test]
fn progress_row_live_lines_include_total_active_wait_and_finish_clears() {
	let mut report_state = ReportState::new(ReportConfig::default());
	let mut run_state = RunState::new(PathBuf::from("/run"));
	let record_list = [
		report::report_run_started(Some((10, 120))),
		report::row_waiting(1, "api-test"),
		report::row_progress(1, progress_snapshot()),
	];
	for record in &record_list {
		feed(&mut report_state, &mut run_state, record);
	}
	let serializer = Ansi::new(&THEME, GlyphMode::Ascii, false);
	assert_eq!(
		super::live::live_line_list(&report_state, &run_state, &serializer),
		[
			"RUN api-test 410|2/1037 1m 32s 4.5 tests/s ETA 1m 08s",
			"RUN patient 3/10 2s",
			"RUN build 1s",
			"WAIT database 1s",
		]
	);
	let finished = report::row_finished(1, ReportOutcome::Failed, 5);
	feed(&mut report_state, &mut run_state, &finished);
	assert_eq!(
		super::live::live_line_list(&report_state, &run_state, &serializer),
		Vec::<String>::new()
	);
}
