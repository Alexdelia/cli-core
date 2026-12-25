use super::dispatch::{ReportDispatch, replay_dispatch, report_dispatch};
use crate::event::TaskOutcome;
use crate::label;
use crate::projection::Frame;
use crate::report::ReportConfig;
use crate::resource;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::report;
use crate::test_support::script;
use crate::test_support::solo::Solo;

fn standard_run(dispatch: ReportDispatch) -> String {
	let mut solo = Solo::new(dispatch);
	[
		script::run_started(None),
		script::started(1, "typos"),
		report::global_info(vec![resource::label(label!("multi-simu"))]),
		script::finished(1, TaskOutcome::Passed, 5),
	]
	.iter()
	.flat_map(|record| solo.apply(record).0)
	.map(|(_, text)| text)
	.collect()
}

#[test]
fn standard_run_shows_its_infos_only_when_replayed() {
	let config = ReportConfig::default();
	let replayed = standard_run(replay_dispatch(PLAIN, false, config));
	let reported = standard_run(report_dispatch(PLAIN, false, config));
	assert!(replayed.contains("OK typos 5ms\n"), "{replayed:?}");
	assert!(replayed.contains("multi-simu"), "{replayed:?}");
	assert!(reported.contains("OK typos 5ms\n"), "{reported:?}");
	assert!(!reported.contains("multi-simu"), "{reported:?}");
}

#[test]
fn no_live_region_exists_before_the_run_header() {
	let dispatch = report_dispatch(TTY, false, ReportConfig::default());
	assert_eq!(
		format!("{dispatch:?}"),
		"ReportDispatch { activated: false, .. }"
	);
	let mut solo = Solo::new(dispatch);
	assert_eq!(solo.settle_live(), Frame::default());
	assert_eq!(solo.redraw_live(), Frame::default());
	assert_eq!(solo.end_live(), Frame::default());
	assert_eq!(solo.erase_live(), Frame::default());
	assert_eq!(solo.hold_live(), Frame::default());
	assert_eq!(solo.release_live(), Frame::default());
	assert_eq!(solo.resize(None), Frame::default());
	assert_eq!(solo.abandon(), Frame::default());
}

#[test]
fn live_calls_reach_the_report_projection() {
	let mut solo = Solo::new(report_dispatch(TTY, false, ReportConfig::default()));
	let _header = solo.apply(&report::report_run_started(Some((6, 60))));
	let _first = solo.apply(&report::row_waiting(1, "first"));
	let _pending = solo.apply(&report::row_waiting(2, "second"));
	assert_ne!(solo.settle_live(), Frame::default());
	assert_ne!(solo.redraw_live(), Frame::default());
	assert_ne!(solo.hold_live(), Frame::default());
	assert_ne!(solo.release_live(), Frame::default());
	assert_eq!(solo.resize(None), Frame::default());
	assert_ne!(solo.end_live(), Frame::default());
	assert_eq!(solo.erase_live(), Frame::default());
	let _redrawn = solo.release_live();
	assert_ne!(solo.erase_live(), Frame::default());
}
