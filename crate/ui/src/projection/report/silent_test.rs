use super::dispatch::{replay_dispatch, report_dispatch, report_projection};
use crate::event::{Record, TaskOutcome};
use crate::projection::{Frame, Projection, RunState};
use crate::report::{ReportConfig, ReportOutcome, ReportStream};
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::test_support::report;
use crate::test_support::script;
use crate::test_support::solo::Solo;

fn silent() -> ReportConfig {
	ReportConfig {
		all: true,
		stream: ReportStream::Silent,
		verbose: true,
		..ReportConfig::default()
	}
}

fn report_run() -> [Record; 10] {
	[
		report::report_run_started(Some((6, 60))),
		report::global_warn("careful"),
		report::row_waiting(1, "typos"),
		script::timed(100, report::row_started(1, "typos")),
		report::row_failing_diagnostic(1, "a.rs", 1, "bad"),
		script::debug(),
		script::timed(1100, script::run_tick()),
		script::resized(10, 40),
		report::row_finished(1, ReportOutcome::Failed, 5),
		report::report_summary(Some(1), TaskOutcome::Failed, 0, 1, 9),
	]
}

fn assert_silent<P>(projection: P)
where
	P: Projection,
{
	let mut solo = Solo::new(projection);
	for record in report_run() {
		assert_eq!(solo.apply(&record), Frame::default(), "{record:?}");
		assert_eq!(solo.settle_live(), Frame::default());
		assert_eq!(solo.redraw_live(), Frame::default());
		assert_eq!(solo.hold_live(), Frame::default());
		assert_eq!(solo.release_live(), Frame::default());
		assert_eq!(solo.erase_live(), Frame::default());
	}
	assert_eq!(solo.end_live(), Frame::default());
	assert_eq!(solo.abandon(), Frame::default());
}

#[test]
fn silent_report_run_draws_nothing_in_any_mode() {
	for mode in [PLAIN, MARKUP, TTY] {
		assert_silent(report_dispatch(mode, true, silent()));
		assert_silent(replay_dispatch(mode, true, silent()));
	}
}

#[test]
fn silent_live_projection_draws_nothing() {
	let mut projection = report_projection(TTY, true, silent());
	let state = RunState::new("/run".into());
	for record in report_run() {
		assert_eq!(projection.apply(&state, &record, None), Frame::default());
	}
}

#[test]
fn silent_config_still_shows_a_standard_run() {
	let mut solo = Solo::new(report_dispatch(PLAIN, false, silent()));
	let text: String = [
		script::run_started(None),
		script::started(1, "typos"),
		script::finished(1, TaskOutcome::Passed, 5),
	]
	.iter()
	.flat_map(|record| solo.apply(record).0)
	.map(|(_, text)| text)
	.collect();
	assert_eq!(text, "OK typos 5ms\n");
}
