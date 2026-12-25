use crate::projection::Frame;
use crate::report::ReportOutcome;
use crate::terminal_escape::AUTOWRAP_OFF;
use crate::test_support::report;
use crate::test_support::report_tty::{apply_text, frame_text, step, tty};
use crate::test_support::script;

#[test]
fn row_changes_within_the_interval_draw_once_and_settle_draws_the_last_state() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	let first = apply_text(&mut solo, &report::row_waiting(1, "first"));
	assert!(first.contains("WAIT first"), "{first:?}");
	let throttled = apply_text(
		&mut solo,
		&script::timed(10, report::row_waiting(2, "second")),
	);
	assert_eq!(throttled, "");
	let settled = frame_text(solo.settle_live());
	assert!(settled.contains("WAIT first"), "{settled:?}");
	assert!(settled.contains("WAIT second"), "{settled:?}");
	assert_eq!(solo.settle_live(), Frame::default());
	let soon = script::timed(20, report::row_started(1, "first"));
	assert_eq!(apply_text(&mut solo, &soon), "");
	let later = script::timed(60, report::row_started(2, "second"));
	let drawn = apply_text(&mut solo, &later);
	assert!(drawn.contains("RUN first"), "{drawn:?}");
	assert!(drawn.contains("RUN second"), "{drawn:?}");
}

#[test]
fn started_row_draws_its_waiting_line_first_when_it_was_never_drawn() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	step(&mut solo, &report::row_waiting(1, "first"));
	for id in 2..=3 {
		let throttled = script::timed(5, report::row_waiting(id, &format!("row-{id}")));
		assert_eq!(apply_text(&mut solo, &throttled), "");
	}
	let drawn_before = script::timed(10, report::row_started(1, "first"));
	assert_eq!(apply_text(&mut solo, &drawn_before), "");
	let never_drawn = script::timed(10, report::row_started(2, "row-2"));
	let drawn = apply_text(&mut solo, &never_drawn);
	assert!(drawn.contains("WAIT row-2"), "{drawn:?}");
	assert!(drawn.contains("WAIT row-3"), "{drawn:?}");
	assert!(!drawn.contains("RUN row-2"), "{drawn:?}");
	let same_batch = script::timed(10, report::row_started(3, "row-3"));
	assert_eq!(apply_text(&mut solo, &same_batch), "");
}

#[test]
fn burst_of_opened_and_started_rows_draws_the_first_state_and_one_waiting_state() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((24, 60))));
	let burst: String = (1..=43)
		.flat_map(|id| {
			let name = format!("row-{id}");
			[
				report::row_waiting(id, &name),
				report::row_started(id, &name),
			]
		})
		.map(|record| apply_text(&mut solo, &record))
		.collect();
	assert_eq!(burst.matches(AUTOWRAP_OFF).count(), 2, "{burst:?}");
	let settled = frame_text(solo.settle_live());
	assert!(settled.contains("RUN row-43"), "{settled:?}");
	step(
		&mut solo,
		&script::timed(50, report::row_waiting(44, "row-44")),
	);
	step(
		&mut solo,
		&script::timed(60, report::row_waiting(45, "row-45")),
	);
	let next_interval = script::timed(60, report::row_started(45, "row-45"));
	let drawn = apply_text(&mut solo, &next_interval);
	assert_eq!(drawn.matches(AUTOWRAP_OFF).count(), 1, "{drawn:?}");
}

#[test]
fn rows_run_in_turn_draw_one_live_state_each_and_two_waiting_states() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((24, 60))));
	let in_turn: String = (1..=43)
		.flat_map(|id| {
			let name = format!("row-{id}");
			[
				report::row_waiting(id, &name),
				report::row_started(id, &name),
				report::row_finished(id, ReportOutcome::Passed, 1),
			]
		})
		.map(|record| apply_text(&mut solo, &record))
		.collect();
	assert_eq!(in_turn.matches("WAIT row-").count(), 2, "{in_turn:?}");
	assert_eq!(in_turn.matches("RUN row-").count(), 43, "{in_turn:?}");
	assert_eq!(in_turn.matches(AUTOWRAP_OFF).count(), 45, "{in_turn:?}");
}

#[test]
fn finished_row_draws_the_pending_state_then_its_line_at_once() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	step(&mut solo, &report::row_waiting(1, "first"));
	step(
		&mut solo,
		&script::timed(10, report::row_started(1, "first")),
	);
	let finished = apply_text(
		&mut solo,
		&script::timed(20, report::row_finished(1, ReportOutcome::Passed, 10)),
	);
	let running_at = finished.find("RUN first").unwrap();
	assert!(
		running_at < finished.find("OK first 10ms").unwrap(),
		"{finished:?}"
	);
}

#[test]
fn tick_draws_a_pending_state_and_nothing_without_a_live_line() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	assert_eq!(
		apply_text(&mut solo, &script::timed(100, script::run_tick())),
		""
	);
	step(
		&mut solo,
		&script::timed(200, report::row_waiting(1, "first")),
	);
	let started = script::timed(210, report::row_started(1, "first"));
	assert_eq!(apply_text(&mut solo, &started), "");
	let ticked = apply_text(&mut solo, &script::timed(1210, script::run_tick()));
	assert!(ticked.contains("RUN first 1s"), "{ticked:?}");
}

#[test]
fn held_live_region_settles_without_drawing() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	step(&mut solo, &report::row_waiting(1, "first"));
	step(
		&mut solo,
		&script::timed(10, report::row_started(1, "first")),
	);
	step(&mut solo, &script::timed(10, script::debug()));
	let _erased = solo.hold_live();
	assert_eq!(frame_text(solo.settle_live()), "");
	let released = frame_text(solo.release_live());
	assert!(released.contains("RUN first"), "{released:?}");
}

#[test]
fn waiting_rows_that_do_not_fit_fold_into_a_count() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((3, 60))));
	for id in 1..=4 {
		step(&mut solo, &report::row_waiting(id, &format!("row-{id}")));
	}
	let drawn = apply_text(
		&mut solo,
		&script::timed(100, report::row_started(4, "row-4")),
	);
	assert_eq!(
		drawn,
		"\r\x1b[J\x1b[?7lWAIT row-1\r\nWAIT row-2\r\nWAIT 2\x1b[?7h\x1b[2F\x1b[J\x1b[?7lWAIT row-1\r\nRUN row-4 0s\r\nWAIT 2\x1b[?7h"
	);
}

#[test]
fn terminal_without_rows_draws_no_live_line() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((0, 60))));
	let drawn = apply_text(&mut solo, &report::row_waiting(1, "first"));
	assert_eq!(drawn, "");
}

#[test]
fn redraw_live_draws_only_an_existing_region() {
	let mut solo = tty(false);
	step(&mut solo, &report::report_run_started(Some((6, 60))));
	assert_eq!(solo.redraw_live(), Frame::default());
	step(&mut solo, &report::row_waiting(1, "first"));
	let redrawn = frame_text(solo.redraw_live());
	assert!(redrawn.contains("WAIT first"), "{redrawn:?}");
}
