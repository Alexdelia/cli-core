use crate::label;
use crate::projection::Sink;
use crate::report::{ReportConfig, ReportDetailBlock, ReportOutcome};
use crate::resource::{self, Label};
use crate::test_support::report;
use crate::test_support::report_append::{applied, config, texts};

fn detail_block(name: &str, location: Option<&str>, line_count: usize) -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(Label::parse(name).unwrap()),
		location.map(str::to_owned),
		vec![vec![resource::label(label!("panic-line"))]; line_count],
	)
}

#[test]
fn detail_blocks_render_before_the_log_pointer_and_cap_framing_and_body_at_20() {
	let record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "api-test"),
		report::row_started(1, "api-test"),
		report::row_failing_diagnostic(1, "a.rs", 1, "bad"),
		report::row_warn(1, "runner: stale"),
		report::row_log_pointer(1, "/run/api.log"),
		report::row_untouched_diagnostic(1, "b.rs", 2, "old"),
		report::row_detail(
			1,
			detail_block("patient-test", Some("backend/test.rs:1:2"), 25),
		),
		report::row_info(1, vec![resource::label(label!("detail"))]),
		report::row_finished(1, ReportOutcome::Failed, 7),
	];
	let entry_list = applied(&record_list, config(false, true));
	let text_list = texts(&entry_list);
	assert_eq!(text_list.len(), 26);
	assert_eq!(text_list[0], "KO api-test 7ms");
	assert_eq!(entry_list[0].0, Sink::Stdout);
	assert_eq!(text_list[1], "error: a.rs:1: bad");
	assert_eq!(text_list[2], "warning: runner: stale");
	assert_eq!(text_list[3], "error: patient-test");
	assert_eq!(text_list[4], "backend/test.rs:1:2:");
	assert_eq!(entry_list[3].0, Sink::Stderr);
	assert_eq!(entry_list[4].0, Sink::Stderr);
	assert_eq!(entry_list[5].0, Sink::Stderr);
	assert_eq!(text_list[23], "error: +7 more lines");
	assert_eq!(text_list[24], "log: /run/api.log");
	assert_eq!(text_list[25], "info: detail");
}

#[test]
fn detail_blocks_default_cap_failing_tests_and_all_lifts() {
	let mut record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "api-test"),
		report::row_started(1, "api-test"),
	];
	record_list.extend(
		(0_u32..35)
			.map(|index| detail_block(&format!("patient-{index}"), None, 1))
			.map(|block| report::row_detail(1, block)),
	);
	record_list.push(report::row_finished(1, ReportOutcome::Failed, 7));
	let text_list = texts(&applied(&record_list, ReportConfig::default()));
	assert_eq!(
		text_list
			.iter()
			.filter(|line| line.starts_with("error: patient-"))
			.count(),
		32
	);
	assert_eq!(
		text_list.last().map(String::as_str),
		Some("error: +3 more failing tests")
	);
	let all_text_list = texts(&applied(&record_list, config(true, false)));
	assert_eq!(
		all_text_list
			.iter()
			.filter(|line| line.starts_with("error: patient-"))
			.count(),
		35
	);
	assert!(
		!all_text_list
			.iter()
			.any(|line| line.contains("more failing"))
	);
}
