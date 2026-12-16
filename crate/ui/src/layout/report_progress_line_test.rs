use std::time::Duration;

use super::{LineShape, report_progress_active, report_progress_total, report_progress_waiting};
use crate::glyph::GlyphMode;
use crate::label;
use crate::report::{ReportProgress, ReportProgressRow, ReportRate};
use crate::resource;
use crate::test_support::shown::{ansi_line, plain_line};
use crate::tone::Tone;

fn progress() -> ReportProgress {
	ReportProgress {
		active_row_list: Vec::new(),
		elapsed: Duration::from_secs(92),
		eta: Some(Duration::from_secs(68)),
		failed: 2,
		finished: 412,
		rate: Some(ReportRate::new(4.5, "tests/s")),
		total: 1037,
		wait_row_list: Vec::new(),
	}
}

#[test]
fn total_row_has_counts_elapsed_rate_and_eta() {
	let line = report_progress_total(&label!("api-test"), &progress(), LineShape::Terminal);
	assert_eq!(line.tone, Tone::Pending);
	assert_eq!(
		plain_line(&line),
		"RUN api-test 410|2/1037 1m 32s 4.5 tests/s ETA 1m 08s"
	);
}

#[test]
fn total_row_renders_missing_rate_and_eta_as_placeholders() {
	let progress = ReportProgress::new(5);
	let line = report_progress_total(&label!("api-test"), &progress, LineShape::Terminal);
	assert_eq!(plain_line(&line), "RUN api-test 0|0/5 0s -- ETA --");
}

#[test]
fn active_row_shows_optional_count_and_elapsed() {
	let counted = ReportProgressRow::active(
		resource::label(label!("patient")),
		Some(3),
		Some(10),
		Duration::from_millis(4200),
	);
	assert_eq!(
		plain_line(&report_progress_active(&counted, LineShape::Terminal)),
		"RUN patient 3/10 4s"
	);
	let uncounted = ReportProgressRow::active(
		resource::label(label!("build")),
		None,
		None,
		Duration::from_millis(500),
	);
	assert_eq!(
		plain_line(&report_progress_active(&uncounted, LineShape::Terminal)),
		"RUN build 0s"
	);
}

#[test]
fn waiting_row_shows_optional_count_and_elapsed() {
	let waiting =
		ReportProgressRow::waiting(resource::label(label!("database")), Duration::from_secs(2));
	assert_eq!(
		plain_line(&report_progress_waiting(&waiting, LineShape::Terminal)),
		"WAIT database 2s"
	);
	let mut counted = waiting;
	counted.done = Some(1);
	counted.total = Some(4);
	assert_eq!(
		plain_line(&report_progress_waiting(&counted, LineShape::Terminal)),
		"WAIT database 1/4 2s"
	);
}

#[test]
fn total_row_uses_theme_leaves() {
	let line = report_progress_total(&label!("api-test"), &progress(), LineShape::Terminal);
	let colored = ansi_line(GlyphMode::Ascii, &line);
	assert!(colored.contains("api-test"), "{colored:?}");
	assert!(colored.contains("4.5 tests/s"), "{colored:?}");
	assert!(colored.contains("ETA"), "{colored:?}");
}
