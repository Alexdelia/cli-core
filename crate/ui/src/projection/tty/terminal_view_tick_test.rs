use super::Tty;
use crate::core_theme::THEME;
use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::projection::Frame;
use crate::test_support::script;
use crate::test_support::solo::Solo;
use crate::test_support::tty_frame::{frame_text, started_tty, timed_output, timed_tick};

#[test]
fn tick_draws_held_output() {
	let mut tty = started_tty();
	assert_ne!(timed_output(&mut tty, 0, "first"), Frame::default());
	assert_eq!(timed_output(&mut tty, 20, "second"), Frame::default());
	let text = frame_text(timed_tick(&mut tty, 70));
	assert!(text.contains("second"));
}

#[test]
fn tick_redraws_the_elapsed_of_a_silent_task() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, false));
	tty.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	tty.feed(&[script::timed(-100, script::started(1, "build"))]);
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	let one_second = frame_text(timed_tick(&mut tty, 1150));
	assert!(one_second.contains("build\t1s\r\nfirst"), "{one_second:?}");
	let three_second = frame_text(tty.apply(&script::timed(3100, script::run_tick())));
	assert!(
		three_second.contains("build\t3s\r\nfirst"),
		"{three_second:?}"
	);
}

#[test]
fn tick_without_a_running_task_draws_nothing() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(
		0,
		script::finished(1, TaskOutcome::Passed, 1),
	)]);
	assert_eq!(timed_tick(&mut tty, 1000), Frame::default());
}

#[test]
fn tick_before_throttle_due_draws_nothing() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	tty.feed(&[script::timed(20, script::output(1, "second"))]);
	assert_eq!(timed_tick(&mut tty, 40), Frame::default());
}

#[test]
fn partial_held_by_throttle_then_drawn_by_tick() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	let held = tty.apply(&script::timed(20, script::partial(1, "Building 3/8")));
	assert_eq!(held, Frame::default());
	let text = frame_text(timed_tick(&mut tty, 70));
	assert!(text.ends_with("first\r\nBuilding 3/8\x1b[?7h"), "{text:?}");
}

#[test]
fn partial_of_a_task_not_running_draws_nothing() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(
		0,
		script::finished(1, TaskOutcome::Passed, 1),
	)]);
	let late = script::timed(100, script::partial(1, "late 1/8"));
	assert_eq!(tty.apply(&late), Frame::default());
	let stray = script::timed(200, script::partial(9, "stray 1/8"));
	assert_eq!(tty.apply(&stray), Frame::default());
	assert_eq!(timed_tick(&mut tty, 300), Frame::default());
	assert_eq!(tty.redraw_live(), Frame::default());
}

#[test]
fn partial_of_an_unknown_task_leaves_the_throttle_alone() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	tty.feed(&[script::timed(60, script::partial(9, "stray 1/8"))]);
	let text = frame_text(timed_output(&mut tty, 70, "second"));
	assert!(text.ends_with("second\x1b[?7h"), "{text:?}");
}

#[test]
fn partial_without_size_draws_nothing() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	tty.feed(&[script::started(1, "build")]);
	let partial = script::timed(100, script::partial(1, "Building 3/8"));
	assert_eq!(tty.apply(&partial), Frame::default());
	let text = frame_text(timed_tick(&mut tty, 200));
	assert!(!text.contains("Building"), "{text:?}");
}

#[test]
fn structural_redraw_restarts_the_throttle() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	tty.feed(&[script::timed(20, script::output(1, "second"))]);
	tty.feed(&[script::timed(30, script::warn("careful"))]);
	assert_eq!(timed_tick(&mut tty, 60), Frame::default());
}
