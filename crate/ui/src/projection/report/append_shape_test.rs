use crate::event::{Record, TaskOutcome};
use crate::label;
use crate::projection::Sink;
use crate::report::{
	ReportConfig, ReportDetailBlock, ReportOutcome, ReportShown, ReportStream, ReportTally,
};
use crate::resource::{self, Label};
use crate::test_support::report;
use crate::test_support::report_append::{applied, texts};

fn shown(shown: ReportShown) -> ReportConfig {
	ReportConfig {
		shown,
		verbose: true,
		..ReportConfig::default()
	}
}

fn run_limited(run_diagnostic_limit: usize, all: bool) -> ReportConfig {
	ReportConfig {
		all,
		run_diagnostic_limit: Some(run_diagnostic_limit),
		..ReportConfig::default()
	}
}

fn row_of(id: u32, name: &str, attached: Vec<Record>, outcome: ReportOutcome) -> Vec<Record> {
	let mut record_list = vec![report::row_waiting(id, name)];
	record_list.extend(attached);
	record_list.push(report::row_finished(id, outcome, 5));
	record_list
}

fn mixed_row_list() -> Vec<Record> {
	[
		row_of(
			1,
			"cached",
			vec![
				report::row_info(1, vec![resource::label(label!("detail"))]),
				report::row_warn(1, "stale cache"),
				report::row_log_pointer(1, "/run/cached.log"),
			],
			ReportOutcome::Cached,
		),
		row_of(
			2,
			"skipped",
			vec![report::row_error(2, "no database")],
			ReportOutcome::Skipped,
		),
		row_of(3, "passed", Vec::new(), ReportOutcome::Passed),
		row_of(4, "failed", Vec::new(), ReportOutcome::Failed),
		vec![report::report_summary(
			Some(1),
			TaskOutcome::Failed,
			1,
			2,
			9,
		)],
	]
	.concat()
}

fn failing_row(id: u32, name: &str, failing_count: u32) -> Vec<Record> {
	let mut attached: Vec<Record> = (1..=failing_count)
		.map(|line| report::row_failing_diagnostic(id, "a.rs", line, "bad"))
		.collect();
	attached.push(report::row_error(id, "runner crashed"));
	attached.push(report::row_log_pointer(id, "/run/row.log"));
	row_of(id, name, attached, ReportOutcome::Failed)
}

fn detail(name: Label) -> ReportDetailBlock {
	ReportDetailBlock::new(
		resource::label(name),
		None,
		vec![vec![resource::label(label!("panicked"))]],
	)
}

#[test]
fn executed_hides_cached_and_skipped_rows_and_keeps_their_runner_notices() {
	let text_list = texts(&applied(&mixed_row_list(), shown(ReportShown::Executed)));
	assert_eq!(
		text_list,
		[
			"warning: stale cache",
			"error: no database",
			"OK passed 5ms",
			"KO failed 5ms",
			"KO 1|1/2 9ms",
		]
	);
}

#[test]
fn failed_prints_only_failed_rows() {
	let text_list = texts(&applied(&mixed_row_list(), shown(ReportShown::Failed)));
	assert_eq!(
		text_list,
		[
			"warning: stale cache",
			"error: no database",
			"KO failed 5ms",
			"KO 1|1/2 9ms",
		]
	);
}

#[test]
fn every_row_is_printed_with_its_attachments_by_default() {
	let text_list = texts(&applied(&mixed_row_list(), shown(ReportShown::default())));
	assert_eq!(
		text_list,
		[
			"CACHE cached",
			"warning: stale cache",
			"log: /run/cached.log",
			"info: detail",
			"SKIP skipped",
			"error: no database",
			"OK passed 5ms",
			"KO failed 5ms",
			"KO 1|1/2 9ms",
		]
	);
}

#[test]
fn stdout_stream_keeps_every_line_on_stdout_in_order() {
	let record_list = [
		row_of(
			1,
			"api-test",
			vec![
				report::row_failing_diagnostic(1, "a.rs", 1, "bad"),
				report::row_detail(1, detail(label!("patient"))),
			],
			ReportOutcome::Failed,
		),
		vec![
			report::global_warn("careful"),
			report::report_summary(Some(1), TaskOutcome::Failed, 0, 1, 9),
		],
	]
	.concat();
	let split = applied(&record_list, ReportConfig::default());
	let merged = applied(
		&record_list,
		ReportConfig {
			stream: ReportStream::Stdout,
			..ReportConfig::default()
		},
	);
	assert!(split.iter().any(|entry| entry.0 == Sink::Stderr));
	assert!(merged.iter().all(|entry| entry.0 == Sink::Stdout));
	assert_eq!(
		texts(&merged),
		[
			"KO api-test 5ms",
			"error: a.rs:1: bad",
			"error: patient",
			"panicked",
			"warning: careful",
			"KO 0|1/1 9ms",
		]
	);
}

#[test]
fn every_tally_adds_the_cached_and_skipped_counts_that_are_not_zero() {
	let every = ReportConfig {
		tally: ReportTally::Every,
		..ReportConfig::default()
	};
	let line = |cached, skipped, config| {
		texts(&applied(
			&[report::passed_summary(cached, skipped, 3, 2010)],
			config,
		))
	};
	assert_eq!(
		line(Some(58), Some(1), every),
		["OK 3|0/3 CACHE 58 SKIP 1 2s 010ms"]
	);
	assert_eq!(line(Some(0), Some(1), every), ["OK 3|0/3 SKIP 1 2s 010ms"]);
	assert_eq!(line(None, None, every), ["OK 3|0/3 2s 010ms"]);
	assert_eq!(
		line(Some(58), Some(1), ReportConfig::default()),
		["OK 3|0/3 2s 010ms"]
	);
}

#[test]
fn run_limit_caps_the_diagnostics_of_every_row_together() {
	let record_list = [failing_row(1, "first", 2), failing_row(2, "second", 3)].concat();
	let text_list = texts(&applied(&record_list, run_limited(3, false)));
	assert_eq!(
		text_list,
		[
			"KO first 5ms",
			"error: a.rs:1: bad",
			"error: a.rs:2: bad",
			"error: runner crashed",
			"log: /run/row.log",
			"KO second 5ms",
			"error: a.rs:1: bad",
			"error: +2 more",
			"error: runner crashed",
			"log: /run/row.log",
		]
	);
}

#[test]
fn used_up_run_limit_counts_hidden_diagnostics_and_blocks_together() {
	let last = row_of(
		2,
		"second",
		vec![
			report::row_failing_diagnostic(2, "b.rs", 1, "bad"),
			report::row_detail(2, detail(label!("patient"))),
			report::row_error(2, "runner crashed"),
			report::row_log_pointer(2, "/run/second.log"),
		],
		ReportOutcome::Failed,
	);
	let record_list = [failing_row(1, "first", 1), last].concat();
	let text_list = texts(&applied(&record_list, run_limited(1, false)));
	assert_eq!(
		text_list[4..],
		[
			"KO second 5ms",
			"error: +2 more",
			"error: runner crashed",
			"log: /run/second.log",
		]
	);
}

#[test]
fn all_lifts_the_run_limit() {
	let text_list = texts(&applied(&failing_row(1, "first", 40), run_limited(1, true)));
	let failing_count = text_list
		.iter()
		.filter(|line| line.starts_with("error: a.rs:"))
		.count();
	assert_eq!(failing_count, 40);
}
