use std::time::Duration;

use super::append::ReportAppend;
use crate::event::{Record, TaskOutcome};
use crate::projection::{Frame, Sink};
use crate::report::{ReportConfig, ReportHeartbeat, ReportOutcome, ReportShown};
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::report;
use crate::test_support::report_append::texts;
use crate::test_support::script;
use crate::test_support::solo::Solo;

const RHYTHM: ReportHeartbeat = ReportHeartbeat {
	after: Duration::from_secs(20),
	every: Duration::from_mins(1),
};

fn beating() -> ReportConfig {
	ReportConfig {
		heartbeat: Some(RHYTHM),
		shown: ReportShown::Failed,
		..ReportConfig::default()
	}
}

fn append(config: ReportConfig) -> Solo<ReportAppend> {
	Solo::new(ReportAppend::new(PLAIN, false, config))
}

fn opened(mut solo: Solo<ReportAppend>) -> Solo<ReportAppend> {
	assert_eq!(
		solo.apply(&report::report_run_started(None)),
		Frame::default()
	);
	solo
}

fn at_second(second: i64, record: Record) -> Record {
	script::timed(second.saturating_mul(1000), record)
}

fn shown(solo: &mut Solo<ReportAppend>, record: &Record) -> Vec<String> {
	texts(&solo.apply(record).0)
}

fn ticked(solo: &mut Solo<ReportAppend>, second_range: impl Iterator<Item = i64>) -> Vec<String> {
	second_range
		.flat_map(|second| shown(solo, &at_second(second, script::run_tick())))
		.collect()
}

fn running(id: u32, name: &str, second: i64) -> [Record; 2] {
	[
		at_second(second, report::row_waiting(id, name)),
		at_second(second, report::row_started(id, name)),
	]
}

#[test]
fn quiet_run_beats_after_the_first_wait_then_at_each_interval() {
	let mut solo = opened(append(beating()));
	solo.feed(&running(1, "coverage", 0));
	assert_eq!(ticked(&mut solo, 1..20), Vec::<String>::new());
	let beat = solo.apply(&at_second(20, script::run_tick()));
	assert_eq!(beat.0, [(Sink::Stdout, "RUN coverage 20s\n".to_owned())]);
	assert_eq!(
		ticked(&mut solo, 21..=200),
		[
			"RUN coverage 1m 20s",
			"RUN coverage 2m 20s",
			"RUN coverage 3m 20s"
		]
	);
}

#[test]
fn late_tick_does_not_delay_the_next_beat() {
	let mut solo = opened(append(beating()));
	solo.feed(&running(1, "coverage", 0));
	let beat_list: Vec<String> = [20_009, 79_999, 80_002, 140_001]
		.into_iter()
		.flat_map(|at_ms| shown(&mut solo, &script::timed(at_ms, script::run_tick())))
		.collect();
	assert_eq!(
		beat_list,
		[
			"RUN coverage 20s",
			"RUN coverage 1m 20s",
			"RUN coverage 2m 20s"
		]
	);
}

#[test]
fn endless_wait_never_beats() {
	let mut solo = opened(append(ReportConfig {
		heartbeat: Some(ReportHeartbeat {
			after: Duration::MAX,
			every: Duration::MAX,
		}),
		..beating()
	}));
	solo.feed(&running(1, "coverage", 0));
	assert_eq!(ticked(&mut solo, 1..=100), Vec::<String>::new());
}

#[test]
fn printed_line_restarts_the_first_wait() {
	for printed in [
		report::global_warn("careful"),
		report::row_finished(2, ReportOutcome::Failed, 5),
	] {
		let mut solo = opened(append(beating()));
		solo.feed(&running(1, "coverage", 0));
		solo.feed(&running(2, "clippy", 0));
		assert_eq!(ticked(&mut solo, 1..=30), ["RUN coverage 20s"]);
		assert_eq!(shown(&mut solo, &at_second(30, printed)).len(), 1);
		assert_eq!(ticked(&mut solo, 31..=60), ["RUN coverage 50s"]);
	}
}

#[test]
fn row_event_that_prints_nothing_keeps_the_wait() {
	let mut solo = opened(append(beating()));
	solo.feed(&running(1, "coverage", 0));
	solo.feed(&running(2, "clippy", 5));
	let silent_list = [
		report::row_failing_diagnostic(1, "a.rs", 1, "bad"),
		report::row_finished(2, ReportOutcome::Passed, 5),
		script::debug(),
	];
	for record in silent_list {
		assert_eq!(
			shown(&mut solo, &at_second(15, record)),
			Vec::<String>::new()
		);
	}
	assert_eq!(ticked(&mut solo, 16..=30), ["RUN coverage 20s"]);
}

#[test]
fn row_that_started_first_is_named_whatever_the_order_of_the_rows() {
	let mut solo = opened(append(beating()));
	solo.feed(&[
		report::row_waiting(1, "waiting"),
		report::row_waiting(2, "second"),
		report::row_waiting(3, "first"),
		at_second(1, report::row_started(3, "first")),
		at_second(4, report::row_started(2, "second")),
	]);
	assert_eq!(ticked(&mut solo, 5..=20), ["RUN first 19s"]);
	let first_ended = at_second(70, report::row_finished(3, ReportOutcome::Passed, 5));
	assert_eq!(shown(&mut solo, &first_ended), Vec::<String>::new());
	assert_eq!(ticked(&mut solo, 71..=80), ["RUN second 1m 16s"]);
}

#[test]
fn rows_changing_between_ticks_are_told_as_they_are_at_the_tick() {
	let mut solo = opened(append(beating()));
	for id in 0..=6 {
		let start = i64::from(id).saturating_mul(3);
		solo.feed(&running(id, &format!("row-{id}"), start));
		let ended = script::timed(
			start.saturating_mul(1000).saturating_add(2500),
			report::row_finished(id, ReportOutcome::Passed, 2500),
		);
		assert_eq!(shown(&mut solo, &ended), Vec::<String>::new());
	}
	assert_eq!(ticked(&mut solo, 21..=25), Vec::<String>::new());
	solo.feed(&running(9, "late", 26));
	assert_eq!(ticked(&mut solo, 27..=40), ["RUN late 1s"]);
}

#[test]
fn row_waiting_again_is_not_running() {
	let mut solo = opened(append(beating()));
	solo.feed(&running(1, "coverage", 0));
	solo.feed(&[at_second(1, report::row_waiting(1, "coverage"))]);
	assert_eq!(ticked(&mut solo, 2..=100), Vec::<String>::new());
}

#[test]
fn ended_run_and_run_without_a_heartbeat_never_beat() {
	let mut ended = opened(append(beating()));
	ended.feed(&running(1, "coverage", 0));
	let summary = report::report_summary(Some(0), TaskOutcome::Passed, 0, 0, 9);
	assert_eq!(shown(&mut ended, &summary), ["OK 0|0/0 9ms"]);
	let mut plain = opened(append(ReportConfig::default()));
	plain.feed(&running(1, "coverage", 0));
	let mut run_log = opened(Solo::new(ReportAppend::run_log(PLAIN, beating())));
	run_log.feed(&running(1, "coverage", 0));
	for solo in [&mut ended, &mut plain, &mut run_log] {
		assert_eq!(ticked(solo, 1..=100), Vec::<String>::new());
	}
}

#[test]
fn terminal_lent_to_a_child_gets_no_beat_and_its_return_restarts_the_wait() {
	let mut solo = opened(append(beating()));
	solo.feed(&running(1, "coverage", 0));
	assert_eq!(solo.hold_live(), Frame::default());
	assert_eq!(solo.hold_live(), Frame::default());
	assert_eq!(ticked(&mut solo, 1..=30), Vec::<String>::new());
	assert_eq!(solo.release_live(), Frame::default());
	assert_eq!(ticked(&mut solo, 31..=60), Vec::<String>::new());
	assert_eq!(solo.release_live(), Frame::default());
	assert_eq!(ticked(&mut solo, 61..=90), ["RUN coverage 1m 20s"]);
}

#[test]
fn past_record_never_beats_and_the_next_live_tick_does() {
	let mut solo = opened(Solo::new(
		ReportAppend::new(PLAIN, false, beating()).replayed(),
	));
	solo.feed(&running(1, "coverage", 0));
	assert_eq!(ticked(&mut solo, 1..=300), Vec::<String>::new());
	assert_eq!(solo.settle_live(), Frame::default());
	assert_eq!(ticked(&mut solo, 301..=330), ["RUN coverage 5m 01s"]);
}
