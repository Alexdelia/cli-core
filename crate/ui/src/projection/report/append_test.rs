use super::append::ReportAppend;
use crate::event::{Record, TaskOutcome};
use crate::label;
use crate::projection::Sink;
use crate::report::{ReportConfig, ReportDetailBlock, ReportOutcome};
use crate::resource::{self, Label};
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::report;
use crate::test_support::script;
use crate::test_support::solo::Solo;

fn config(all: bool, verbose: bool) -> ReportConfig {
	ReportConfig {
		all,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit: 32,
		verbose,
	}
}

fn applied(record_list: &[Record], config: ReportConfig) -> Vec<(Sink, String)> {
	let mut solo = Solo::new(ReportAppend::new(PLAIN, false, config));
	record_list
		.iter()
		.flat_map(|record| solo.apply(record).0)
		.collect()
}

fn texts(entry_list: &[(Sink, String)]) -> Vec<String> {
	entry_list
		.iter()
		.map(|entry| entry.1.trim_end().to_owned())
		.collect()
}

fn row_records(id: u32, name: &str, outcome: ReportOutcome, duration_ms: u64) -> Vec<Record> {
	vec![
		report::row_waiting(id, name),
		report::row_started(id, name),
		report::row_finished(id, outcome, duration_ms),
	]
}

#[test]
fn rows_emit_in_finish_order_and_hide_trace_tasks_by_default() {
	let mut record_list = vec![report::report_run_started(None)];
	record_list.push(report::trace_started_with(10, "build", &["cargo", "build"]));
	record_list.extend(row_records(1, "first", ReportOutcome::Failed, 4));
	record_list.extend(row_records(2, "second", ReportOutcome::Passed, 2));
	record_list.push(report::trace_finished(10, TaskOutcome::Passed, 340));
	record_list.push(report::report_summary(
		Some(1),
		TaskOutcome::Failed,
		1,
		2,
		9,
	));
	let entry_list = applied(&record_list, ReportConfig::default());
	assert!(entry_list.iter().all(|entry| entry.0 == Sink::Stdout));
	assert_eq!(
		texts(&entry_list),
		["KO first 4ms", "OK second 2ms", "KO 1|1/2 9ms"]
	);
}

#[test]
fn cache_and_skip_rows_have_no_duration() {
	let mut record_list = vec![report::report_run_started(None)];
	record_list.extend(row_records(1, "clippy", ReportOutcome::Cached, 99));
	record_list.extend(row_records(2, "prep", ReportOutcome::Skipped, 99));
	record_list.extend(row_records(3, "typos", ReportOutcome::Passed, 12));
	record_list.push(report::report_summary(
		Some(0),
		TaskOutcome::Passed,
		1,
		1,
		15,
	));
	let entry_list = applied(&record_list, ReportConfig::default());
	assert_eq!(
		texts(&entry_list),
		[
			"CACHE clippy",
			"SKIP prep",
			"OK typos 12ms",
			"OK 1|0/1 15ms"
		]
	);
}

#[test]
fn failing_block_is_capped_and_ordered_on_its_frame() {
	let mut record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "typos"),
		report::row_started(1, "typos"),
	];
	for line in 1..=40 {
		record_list.push(report::row_failing_diagnostic(1, "a.py", line, "bad"));
	}
	record_list.push(report::row_error(1, "lint: crashed"));
	record_list.push(report::row_warn(1, "lint: stale"));
	record_list.push(report::row_log_pointer(1, "/run/typos.log"));
	record_list.push(report::row_untouched_diagnostic(1, "b.py", 2, "old"));
	record_list.push(report::row_info(1, vec![resource::label(label!("detail"))]));
	record_list.push(report::row_finished(1, ReportOutcome::Failed, 5));
	let entry_list = applied(&record_list, ReportConfig::default());
	let text_list = texts(&entry_list);
	assert_eq!(text_list.len(), 1 + 32 + 1 + 2 + 1);
	assert_eq!(text_list[0], "KO typos 5ms");
	assert_eq!(entry_list[0].0, Sink::Stdout);
	assert_eq!(text_list[1], "error: a.py:1: bad");
	assert_eq!(entry_list[1].0, Sink::Stderr);
	assert_eq!(text_list[32], "error: a.py:32: bad");
	assert_eq!(text_list[33], "error: +8 more");
	assert_eq!(text_list[34], "error: lint: crashed");
	assert_eq!(text_list[35], "warning: lint: stale");
	assert_eq!(
		entry_list[36],
		(Sink::Stdout, "log: /run/typos.log\n".to_owned())
	);
	assert!(!text_list.iter().any(|line| line.contains("old")));
	assert!(!text_list.iter().any(|line| line.contains("detail")));
}

#[test]
fn all_lifts_cap_and_shows_untouched_warning_lines_without_header() {
	let mut record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "typos"),
		report::row_started(1, "typos"),
	];
	for line in 1..=40 {
		record_list.push(report::row_failing_diagnostic(1, "a.py", line, "bad"));
	}
	for line in 1..=3 {
		record_list.push(report::row_untouched_diagnostic(1, "b.py", line, "old"));
	}
	record_list.push(report::row_finished(1, ReportOutcome::Failed, 5));
	record_list.extend([
		report::row_waiting(2, "clippy"),
		report::row_started(2, "clippy"),
		report::row_untouched_diagnostic(2, "c.py", 1, "stale"),
		report::row_finished(2, ReportOutcome::Passed, 3),
	]);
	let entry_list = applied(&record_list, config(true, false));
	let text_list = texts(&entry_list);
	assert_eq!(
		text_list
			.iter()
			.filter(|line| line.starts_with("error: a.py:"))
			.count(),
		40
	);
	assert!(!text_list.iter().any(|line| line.contains("more")));
	assert_eq!(
		text_list
			.iter()
			.filter(|line| line.starts_with("warning: b.py:"))
			.count(),
		3
	);
	assert!(text_list.contains(&"warning: c.py:1: stale".to_owned()));
	assert!(!text_list.iter().any(|line| line.contains("not touched")));
}

#[test]
fn passing_row_emits_untouched_only_when_all_is_enabled() {
	let record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "clippy"),
		report::row_started(1, "clippy"),
		report::row_untouched_diagnostic(1, "b.py", 1, "old"),
		report::row_finished(1, ReportOutcome::Passed, 3),
	];
	let hidden = applied(&record_list, ReportConfig::default());
	assert_eq!(texts(&hidden), ["OK clippy 3ms"]);
	let shown = applied(&record_list, config(true, false));
	assert_eq!(texts(&shown), ["OK clippy 3ms", "warning: b.py:1: old"]);
}

#[test]
fn verbose_shows_info_and_trace_rows_in_finish_order() {
	let mut record_list = vec![
		report::report_run_started(None),
		report::trace_started_with(10, "build", &["cargo", "build"]),
		report::row_waiting(1, "typos"),
		report::row_started(1, "typos"),
		report::row_info(1, vec![resource::label(label!("detail"))]),
	];
	record_list.push(report::trace_finished(10, TaskOutcome::Passed, 340));
	record_list.push(report::row_finished(1, ReportOutcome::Passed, 7));
	let hidden = applied(&record_list, ReportConfig::default());
	assert_eq!(texts(&hidden), ["OK typos 7ms"]);
	let shown = applied(&record_list, config(false, true));
	assert_eq!(
		texts(&shown),
		["OK build cargo build 340ms", "OK typos 7ms", "info: detail"]
	);
}

#[test]
fn verbose_and_all_are_independent() {
	let record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "typos"),
		report::row_started(1, "typos"),
		report::row_untouched_diagnostic(1, "b.py", 1, "old"),
		report::row_info(1, vec![resource::label(label!("detail"))]),
		report::row_finished(1, ReportOutcome::Passed, 3),
	];
	let verbose_only = texts(&applied(&record_list, config(false, true)));
	assert_eq!(verbose_only, ["OK typos 3ms", "info: detail"]);
	let all_only = texts(&applied(&record_list, config(true, false)));
	assert_eq!(all_only, ["OK typos 3ms", "warning: b.py:1: old"]);
}

#[test]
fn global_notices_emit_outside_row_blocks_and_info_needs_verbose() {
	let record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "typos"),
		report::global_warn("careful"),
		report::global_info(vec![resource::label(label!("docker"))]),
		report::row_started(1, "typos"),
		report::row_finished(1, ReportOutcome::Passed, 7),
	];
	let hidden = applied(&record_list, ReportConfig::default());
	assert_eq!(
		hidden,
		[
			(Sink::Stderr, "warning: careful\n".to_owned()),
			(Sink::Stdout, "OK typos 7ms\n".to_owned()),
		]
	);
	let shown = applied(&record_list, config(false, true));
	assert_eq!(
		texts(&shown),
		["warning: careful", "info: docker", "OK typos 7ms"]
	);
}

#[test]
fn summary_zero_counts_render_ok_zero_zero_zero() {
	let record_list = vec![
		report::report_run_started(None),
		report::row_waiting(1, "clippy"),
		report::row_started(1, "clippy"),
		report::row_finished(1, ReportOutcome::Cached, 99),
		report::report_summary(Some(0), TaskOutcome::Passed, 0, 0, 4),
	];
	let entry_list = applied(&record_list, ReportConfig::default());
	assert_eq!(texts(&entry_list), ["CACHE clippy", "OK 0|0/0 4ms"]);
}

#[test]
fn debug_requires_show_debug_and_tty_mode_still_uses_log_shapes_for_append() {
	let record = script::debug();
	let mut append = Solo::new(ReportAppend::new(TTY, false, ReportConfig::default()));
	assert_eq!(append.apply(&record).0, Vec::new());
	let mut shown = Solo::new(ReportAppend::new(TTY, true, ReportConfig::default()));
	let frame = shown.apply(&record).0;
	assert!(frame[0].1.contains("spawned"), "{frame:?}");
}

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
