#![cfg(feature = "report")]

use std::time::Duration;

use app::Exit;
use app::test_support::sandbox::Sandbox;
use proc::Interrupt;
use ui::test_support::captured_on::captured_on;
use ui::{OutputOption, ReportConfig, ReportOutcome, ReportShown, ReportStream, Terminal};

use crate::test_support::report_run::{finished_row, open_report_log, report_run};
use crate::{ReportSelector, RunChoice, RunSelector, View, show_run, show_run_with};

const PLAIN_FLAG: ReportSelector = ReportSelector {
	all: false,
	verbose: false,
};

fn failed_only() -> ReportConfig {
	ReportConfig {
		diagnostic_limit: 2,
		failed_label_limit: 1,
		shown: ReportShown::Failed,
		..ReportConfig::default()
	}
}

fn silent() -> ReportConfig {
	ReportConfig {
		stream: ReportStream::Silent,
		..failed_only()
	}
}

fn selector(report: ReportSelector) -> RunSelector {
	RunSelector {
		any_scope: false,
		debug: false,
		limit: 20,
		list: false,
		report,
		run: Some(RunChoice::Run("latest".to_owned())),
	}
}

fn shown_with(
	sandbox: &Sandbox,
	view: View,
	flag: ReportSelector,
	config: ReportConfig,
) -> (Exit, String, usize) {
	let mut captured = captured_on(Terminal::default());
	let exit = show_run_with(
		view,
		&selector(flag),
		config,
		OutputOption::default(),
		sandbox.context(&mut captured.stdio),
	);
	let err = captured.err.text().unwrap();
	let diagnostic_count = err.matches("error: a.rs:").count();
	(exit, captured.out.text().unwrap(), diagnostic_count)
}

fn recorded_shown(flag: ReportSelector, config: ReportConfig) -> (String, usize) {
	let sandbox = Sandbox::new().unwrap();
	report_run(&sandbox);
	let (exit, out, diagnostic_count) = shown_with(&sandbox, View::Report, flag, config);
	assert_eq!(exit, Exit::Ok);
	(out, diagnostic_count)
}

#[test]
fn report_view_shows_a_run_as_the_given_config_says() {
	assert_eq!(
		recorded_shown(PLAIN_FLAG, failed_only()),
		("KO typos 5ms\nKO 0|1/1 9ms typos\n".to_owned(), 2)
	);
	assert_eq!(recorded_shown(PLAIN_FLAG, silent()), (String::new(), 0));
}

#[test]
fn flags_of_the_selector_widen_the_given_config() {
	let all = ReportSelector {
		all: true,
		..PLAIN_FLAG
	};
	assert_eq!(
		recorded_shown(all, failed_only()),
		(
			"CACHE clippy\nKO typos 5ms\nKO 0|1/1 9ms typos\n".to_owned(),
			40
		)
	);
	let verbose = ReportSelector {
		verbose: true,
		..PLAIN_FLAG
	};
	assert_eq!(
		recorded_shown(verbose, failed_only()),
		(
			"OK build 0ms\nCACHE clippy\nKO typos 5ms\ninfo: detail\nKO 0|1/1 9ms typos\n"
				.to_owned(),
			2
		)
	);
}

#[test]
fn flags_already_in_the_config_are_kept() {
	let wide = ReportConfig {
		all: true,
		verbose: true,
		..failed_only()
	};
	assert_eq!(
		recorded_shown(PLAIN_FLAG, wide),
		(
			"OK build 0ms\nKO typos 5ms\ninfo: detail\nKO 0|1/1 9ms typos\n".to_owned(),
			40
		)
	);
}

#[test]
fn replay_view_ignores_the_given_config() {
	let sandbox = Sandbox::new().unwrap();
	report_run(&sandbox);
	let mut plain = captured_on(Terminal::default());
	let exit = show_run(
		View::Replay,
		&selector(PLAIN_FLAG),
		OutputOption::default(),
		sandbox.context(&mut plain.stdio),
	);
	let (replay_exit, out, _) = shown_with(&sandbox, View::Replay, PLAIN_FLAG, silent());
	assert_eq!((replay_exit, out), (exit, plain.out.text().unwrap()));
}

#[test]
fn live_run_is_followed_as_the_given_config_says() {
	let sandbox = Sandbox::new()
		.unwrap()
		.interrupted(vec![(Duration::from_secs(1), Interrupt::Interrupt)]);
	let mut live = captured_on(Terminal::default());
	let mut log = open_report_log(&mut live.stdio, &sandbox.log_root());
	finished_row(&mut log, 0, "clippy", ReportOutcome::Passed, |_| {});
	finished_row(&mut log, 1, "typos", ReportOutcome::Failed, |_| {});
	assert_eq!(
		shown_with(&sandbox, View::Report, PLAIN_FLAG, failed_only()),
		(Exit::Code(130), "KO typos 5ms\n".to_owned(), 0)
	);
	drop(log);
}
