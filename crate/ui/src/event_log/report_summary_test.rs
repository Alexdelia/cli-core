#![cfg(feature = "report")]

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock as _, SystemClock};

use crate::console::Mode;
use crate::event::TerminalSize;
use crate::event_log::{EventLog, follow_report_with};
use crate::report::{ReportConfig, ReportOutcome, ReportTally};
use crate::resource::Label;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::clock;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::report_log::{finish_row, open_report_in, replay, waiting_row};
use crate::test_support::run_input::START;
use crate::test_support::screen::history_in;

const SCREEN: TerminalSize = TerminalSize { cols: 80, rows: 8 };
const SUMMARY: &str = "KO 1|3/4 CACHE 1 SKIP 1 WAIT 1 9ms clippy test +1";

fn config() -> ReportConfig {
	ReportConfig {
		failed_label_limit: 2,
		tally: ReportTally::Every,
		..ReportConfig::default()
	}
}

fn reported(root: &Path, mode: Mode) -> (PathBuf, String) {
	let mut live = captured(Some((SCREEN.rows, SCREEN.cols)));
	let at = clock().now();
	let mut log: EventLog<'_> = open_report_in(&mut live.stdio, root, mode, config());
	for (index, (name, outcome)) in [
		("clippy", ReportOutcome::Failed),
		("rustfmt", ReportOutcome::Passed),
		("typos", ReportOutcome::Cached),
		("test", ReportOutcome::Failed),
		("audit", ReportOutcome::Skipped),
		("coverage", ReportOutcome::Failed),
		("docs", ReportOutcome::Waiting),
	]
	.into_iter()
	.enumerate()
	{
		let label = Label::parse(name).unwrap();
		let id = waiting_row(&mut log, at, u32::try_from(index).unwrap(), label);
		finish_row(&mut log, at, id, outcome, Duration::from_millis(4));
	}
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(at, Duration::from_millis(9)).unwrap();
	(run_dir, live.out.text().unwrap())
}

fn summary_of(text: &str) -> String {
	let line_list = history_in(SCREEN, text.replace('\n', "\r\n").as_bytes()).unwrap();
	let last = line_list
		.into_iter()
		.rfind(|line| !line.is_empty())
		.unwrap();
	last.split_whitespace().collect::<Vec<&str>>().join(" ")
}

#[tokio::test(start_paused = true)]
async fn every_view_of_a_run_ends_with_the_same_summary() {
	for mode in [PLAIN, TTY] {
		let tmp = tempfile::tempdir().unwrap();
		let root = private_root(&tmp).unwrap();
		let (run_dir, live) = reported(&root, mode);
		let run_log = fs::read_to_string(run_dir.join("run.log")).unwrap();
		let mut followed = captured(None);
		let clock = SystemClock::at(START);
		follow_report_with(&run_dir, &mut followed.stdio, mode, false, config(), &clock)
			.await
			.unwrap();
		for text in [
			live,
			run_log,
			replay(&run_dir, PLAIN, config()).0,
			replay(&run_dir, TTY, config()).0,
			followed.out.text().unwrap(),
		] {
			assert_eq!(summary_of(&text), SUMMARY);
		}
	}
}
