use crate::report::{ReportConfig, ReportOutcome, ReportShown, ReportStream, ReportTally};
use crate::test_support::report;
use crate::test_support::report_tty::{apply_text, configured_tty, step};

fn shown(shown: ReportShown) -> ReportConfig {
	ReportConfig {
		shown,
		..ReportConfig::default()
	}
}

#[test]
fn hidden_row_leaves_the_live_region_without_a_line() {
	let mut solo = configured_tty(shown(ReportShown::Failed));
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	let waiting = apply_text(&mut solo, &report::row_waiting(1, "typos"));
	assert!(waiting.contains("WAIT typos"), "{waiting:?}");
	let hidden = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Passed, 5),
	);
	assert_eq!(hidden, "");
	let settled = solo.settle_live();
	assert_eq!(settled.0.len(), 1);
	assert_eq!(settled.0[0].1, "\r\x1b[J");
}

#[test]
fn hidden_row_with_a_runner_notice_prints_only_the_notice() {
	let mut solo = configured_tty(shown(ReportShown::Executed));
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	step(&mut solo, &report::row_waiting(1, "typos"));
	step(&mut solo, &report::row_warn(1, "stale cache"));
	step(&mut solo, &report::row_log_pointer(1, "/run/typos.log"));
	let finished = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Cached, 0),
	);
	assert_eq!(finished, "\r\x1b[Jwarning: stale cache\r\n");
}

#[test]
fn stdout_stream_changes_nothing_on_a_live_terminal() {
	let record_list = [
		report::report_run_started(Some((6, 60))),
		report::row_waiting(1, "typos"),
		report::row_failing_diagnostic(1, "a.rs", 1, "bad"),
		report::row_finished(1, ReportOutcome::Failed, 5),
	];
	let frame_list = |stream| {
		let mut solo = configured_tty(ReportConfig {
			stream,
			..ReportConfig::default()
		});
		record_list
			.iter()
			.map(|record| apply_text(&mut solo, record))
			.collect::<String>()
	};
	assert_eq!(
		frame_list(ReportStream::Split),
		frame_list(ReportStream::Stdout)
	);
}

#[test]
fn every_tally_shows_cached_and_skipped_counts_on_a_live_terminal() {
	let mut solo = configured_tty(ReportConfig {
		tally: ReportTally::Every,
		..ReportConfig::default()
	});
	let summary = apply_text(&mut solo, &report::passed_summary(Some(58), Some(1), 3, 9));
	assert!(summary.contains("CACHE 58"), "{summary:?}");
	assert!(summary.contains("SKIP 1"), "{summary:?}");
}

#[test]
fn run_limit_counts_what_a_live_terminal_hides() {
	let mut solo = configured_tty(ReportConfig {
		run_diagnostic_limit: Some(1),
		..ReportConfig::default()
	});
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	step(&mut solo, &report::row_waiting(1, "typos"));
	for line in 1..=3 {
		step(
			&mut solo,
			&report::row_failing_diagnostic(1, "a.rs", line, "bad"),
		);
	}
	let finished = apply_text(
		&mut solo,
		&report::row_finished(1, ReportOutcome::Failed, 5),
	);
	assert!(finished.contains("error: a.rs:1: bad\r\n"), "{finished:?}");
	assert!(!finished.contains("a.rs:2"), "{finished:?}");
	assert!(finished.contains("error: +2 more\r\n"), "{finished:?}");
}
