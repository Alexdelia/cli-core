#![cfg(feature = "report")]

use std::fs;
use std::iter;
use std::path::Path;
use std::time::Duration;

use clock::{Clock as _, SystemClock};

use crate::event::{Record, TaskOutcome};
use crate::event_log::follow_report_with;
use crate::label;
use crate::report::{ReportConfig, ReportHeartbeat, ReportOutcome};
use crate::test_support::captured::captured;
use crate::test_support::emit_input::clock;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::report;
use crate::test_support::report_log::{finish_row, open_report_with, replay, waiting_row};
use crate::test_support::run_input::START;
use crate::test_support::script;

const FINISHED: &str = "OK coverage 1m 30s\nOK 1|0/1 1m 30s\n";

fn beating() -> ReportConfig {
	ReportConfig {
		heartbeat: Some(ReportHeartbeat {
			after: Duration::from_secs(20),
			every: Duration::from_mins(1),
		}),
		..ReportConfig::default()
	}
}

fn ticks(second_range: impl Iterator<Item = i64>) -> impl Iterator<Item = Record> {
	second_range.map(|second| script::timed(second.saturating_mul(1000), script::run_tick()))
}

async fn followed(dir: &Path, clock: &SystemClock) -> String {
	let mut follow = captured(None);
	follow_report_with(dir, &mut follow.stdio, PLAIN, false, beating(), clock)
		.await
		.unwrap();
	assert_eq!(follow.err.text().unwrap(), "");
	follow.out.text().unwrap()
}

#[tokio::test(start_paused = true)]
async fn beat_is_shown_live_and_never_in_the_log_or_a_later_view() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(None);
	let clock = clock();
	let mut log = open_report_with(&mut live.stdio, &root, beating());
	let row = waiting_row(&mut log, clock.now(), 0, label!("coverage"));
	log.report_started(clock.now(), row, label!("coverage"))
		.unwrap();
	for _ in 0_i32..90_i32 {
		clock.advance(Duration::from_secs(1));
		log.tick(clock.now(), None).unwrap();
		log.settle_live().unwrap();
	}
	finish_row(
		&mut log,
		clock.now(),
		row,
		ReportOutcome::Passed,
		clock.elapsed(),
	);
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	assert_eq!(
		live.out.text().unwrap(),
		["RUN coverage 20s\nRUN coverage 1m 20s\n", FINISHED].concat()
	);
	assert_eq!(
		fs::read_to_string(run_dir.join("run.log")).unwrap(),
		FINISHED
	);
	assert_eq!(replay(&run_dir, PLAIN, beating()).0, FINISHED);
	let follow_clock = SystemClock::at(START);
	assert_eq!(followed(&run_dir, &follow_clock).await, FINISHED);
}

#[tokio::test(start_paused = true)]
async fn follower_of_a_quiet_run_beats_once_for_what_it_missed() {
	let opening: Vec<Record> = [
		report::report_run_started(None),
		report::row_waiting(0, "coverage"),
		report::row_started(0, "coverage"),
	]
	.into_iter()
	.chain(ticks(1..=300))
	.collect();
	let run = LiveRun::start(&opening);
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(Duration::from_secs(1)).await;
		run.append_record_list(&ticks(iter::once(301).chain(iter::once(302))).collect::<Vec<_>>());
		clock.sleep(Duration::from_secs(1)).await;
		run.append_record_list(&[
			report::row_finished(0, ReportOutcome::Passed, 90_000),
			report::report_summary(Some(0), TaskOutcome::Passed, 1, 1, 90_000),
		]);
	};
	let (shown, ()) = tokio::join!(followed(run.path(), &clock), write);
	assert_eq!(shown, ["RUN coverage 5m 01s\n", FINISHED].concat());
	assert_eq!(replay(run.path(), PLAIN, beating()).0, FINISHED);
}
