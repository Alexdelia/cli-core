#![cfg(feature = "report")]

use std::fs;
use std::time::Duration;

use clock::Clock as _;

use crate::event::{Notice, ReportRowId, TaskId};
use crate::label;
use crate::prose;
use crate::report::{ReportConfig, ReportOutcome, ReportShown, ReportStream};
use crate::resource;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::clock;
use crate::test_support::private_root::private_root;
use crate::test_support::report_log::{finish_row, open_report_with, waiting_row};

const DIAGNOSTIC_COUNT: u32 = 40;

fn narrow_config(verbose: bool) -> ReportConfig {
	ReportConfig {
		diagnostic_limit: 1,
		run_diagnostic_limit: Some(0),
		shown: ReportShown::Failed,
		stream: ReportStream::Stdout,
		verbose,
		..ReportConfig::default()
	}
}

fn run_output(config: ReportConfig) -> (String, String) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let at = clock.now();
	let mut log = open_report_with(&mut captured.stdio, &root, config);
	assert_eq!(log.report_config(), Some(config));
	let cached = waiting_row(&mut log, at, 1, label!("clippy"));
	log.info(at, Some(cached.0), vec![resource::label(label!("reused"))])
		.unwrap();
	finish_row(&mut log, at, cached, ReportOutcome::Cached, Duration::ZERO);
	let failed = waiting_row(&mut log, at, 2, label!("typos"));
	for line in 1..=DIAGNOSTIC_COUNT {
		let fragment = resource::diagnostic(Some("a.rs"), Some(line), "bad");
		log.error(
			at,
			Some(ReportRowId(TaskId(2)).0),
			Notice::from(prose!("{}", fragment)),
		)
		.unwrap();
	}
	let untouched = resource::diagnostic::untouched(Some("b.rs"), Some(1), "old");
	log.warn(at, Some(failed.0), Notice::from(prose!("{}", untouched)))
		.unwrap();
	finish_row(
		&mut log,
		at,
		failed,
		ReportOutcome::Failed,
		Duration::from_millis(4),
	);
	let run_log = log.run_dir().join("run.log");
	let _outcome = log.finish(at, clock.elapsed()).unwrap();
	(
		captured.out.text().unwrap(),
		fs::read_to_string(run_log).unwrap(),
	)
}

#[test]
fn run_log_is_complete_when_the_console_is_narrowed() {
	let (out, run_log) = run_output(narrow_config(false));
	assert!(!out.contains("clippy"), "{out:?}");
	assert!(out.contains("error: +40 more\n"), "{out:?}");
	assert!(run_log.contains("CACHE clippy\n"), "{run_log:?}");
	assert_eq!(run_log.matches("error: a.rs:").count(), 40);
	assert!(run_log.contains("warning: b.rs:1: old\n"), "{run_log:?}");
	assert!(!run_log.contains("more"), "{run_log:?}");
	assert!(!run_log.contains("reused"), "{run_log:?}");
}

#[test]
fn run_log_keeps_the_verbose_choice() {
	let (_out, run_log) = run_output(narrow_config(true));
	assert!(run_log.contains("info: reused\n"), "{run_log:?}");
}
