use std::path::Path;
use std::time::Duration;

use super::{LineShape, report_row, report_running, report_waiting, report_waiting_count};
use crate::glyph::GlyphMode;
use crate::label;
use crate::report::ReportOutcome;
use crate::resource::Label;
use crate::test_support::shown::{ansi_line, plain_line};

const fn name() -> Label {
	label!("typos")
}

#[test]
fn log_shapes_are_exact_vocabulary_lines() {
	assert_eq!(
		plain_line(&report_row(
			ReportOutcome::Passed,
			&name(),
			Some(Duration::from_millis(511)),
			LineShape::Log
		)),
		"OK typos 511ms"
	);
	assert_eq!(
		plain_line(&report_row(
			ReportOutcome::Failed,
			&name(),
			Some(Duration::from_secs(3)),
			LineShape::Log
		)),
		"KO typos 3s"
	);
	assert_eq!(
		plain_line(&report_row(
			ReportOutcome::Cached,
			&name(),
			Some(Duration::from_millis(99)),
			LineShape::Log
		)),
		"CACHE typos"
	);
	assert_eq!(
		plain_line(&report_row(
			ReportOutcome::Skipped,
			&name(),
			Some(Duration::from_millis(99)),
			LineShape::Log
		)),
		"SKIP typos"
	);
}

#[test]
fn live_tokens_are_wait_and_run_elapsed() {
	let waiting = report_waiting(&name(), LineShape::Terminal);
	assert_eq!(plain_line(&waiting), "WAIT typos");
	let running = report_running(&name(), Duration::from_millis(1250), LineShape::Terminal);
	assert_eq!(plain_line(&running), "RUN typos 1s");
}

#[test]
fn waiting_count_shares_the_waiting_row_token() {
	let folded = report_waiting_count(38, LineShape::Terminal);
	assert_eq!(plain_line(&folded), "WAIT 38");
	let folded_color = ansi_line(GlyphMode::Ascii, &folded);
	let row_color = ansi_line(
		GlyphMode::Ascii,
		&report_waiting(&name(), LineShape::Terminal),
	);
	let folded_token = folded_color.split_once(' ').unwrap().0;
	assert_eq!(folded_token, row_color.split_once(' ').unwrap().0);
}

#[test]
fn cache_token_has_its_own_style_and_ascii_word() {
	let line = report_row(ReportOutcome::Cached, &name(), None, LineShape::Log);
	assert_eq!(plain_line(&line), "CACHE typos");
	let colored = ansi_line(GlyphMode::Ascii, &line);
	assert!(colored.contains("CACHE"), "{colored:?}");
	assert!(!colored.contains("OK"), "{colored:?}");
	assert!(!colored.contains("SKIP"), "{colored:?}");
}

#[test]
fn log_pointer_is_a_log_word_and_path() {
	let path = Path::new("/run/typos.log");
	let line = super::report_log_pointer(path, LineShape::Log);
	assert_eq!(plain_line(&line), "log: /run/typos.log");
}
