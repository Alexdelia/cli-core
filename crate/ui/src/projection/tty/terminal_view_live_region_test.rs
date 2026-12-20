use super::Tty;
use crate::core_theme::THEME;
use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::projection::Frame;
use crate::test_support::script;
use crate::test_support::solo::Solo;
use crate::test_support::tty_frame::{frame_text, started_tty, stdout, timed_output, timed_tick};

#[test]
fn uncolored_view_has_no_sgr() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, false));
	tty.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	tty.feed(&[script::timed(-100, script::started(1, "build"))]);
	let frame = timed_output(&mut tty, 0, "hello\n");
	let text: String = frame.0.into_iter().map(|(_, text)| text).collect();
	assert!(text.contains("hello"), "{text:?}");
	assert!(
		!text.contains("\x1b[0m") && !text.contains("\x1b[1;"),
		"{text:?}"
	);
}

#[test]
fn debug_is_drawn_above_the_live_region_only_when_asked() {
	let mut hidden = started_tty();
	assert_eq!(hidden.apply(&script::debug()), Frame::default());
	let mut shown = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, false).showing_debug(true));
	shown.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	shown.feed(&[script::timed(-100, script::started(1, "build"))]);
	let text: String = shown
		.apply(&script::debug())
		.0
		.into_iter()
		.map(|(_, text)| text)
		.collect();
	assert!(text.contains("debug: proc: spawned"), "{text:?}");
}

#[test]
fn debug_leaves_the_live_region_alone() {
	let mut tty = started_tty();
	assert_eq!(tty.apply(&script::debug()), Frame::default());
}

#[test]
fn erase_live_clears_the_region_once() {
	let mut tty = started_tty();
	assert_eq!(tty.erase_live(), stdout("\r\x1b[J".to_owned()));
	assert_eq!(tty.erase_live(), Frame::default());
}

#[test]
fn held_live_region_stays_erased_until_released() {
	let mut tty = started_tty();
	assert_eq!(tty.hold_live(), stdout("\r\x1b[J".to_owned()));
	assert_eq!(tty.hold_live(), Frame::default());
	assert_eq!(timed_output(&mut tty, 0, "first"), Frame::default());
	assert_eq!(timed_tick(&mut tty, 1000), Frame::default());
	assert_eq!(tty.release_live(), Frame::default());
	let text = frame_text(tty.release_live());
	assert!(text.starts_with("\x1b[?7l"), "{text:?}");
	assert!(text.ends_with("first\x1b[?7h"), "{text:?}");
}

#[test]
fn held_live_region_keeps_permanent_line() {
	let mut tty = started_tty();
	let _frame = tty.hold_live();
	let text = frame_text(tty.apply(&script::finished(1, TaskOutcome::Passed, 1)));
	assert!(text.contains("build"), "{text:?}");
	assert!(!text.contains("RUN"), "{text:?}");
}

#[test]
fn redraw_live_draws_the_region_again() {
	let mut tty = started_tty();
	tty.feed(&[script::timed(0, script::output(1, "first"))]);
	let text = frame_text(tty.redraw_live());
	assert!(text.starts_with("\x1b[1F\x1b[J\x1b[?7l"), "{text:?}");
	assert!(text.ends_with("first\x1b[?7h"), "{text:?}");
}

#[test]
fn redraw_frame() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	let long_command = "x".repeat(94);
	let wide = "\u{4e2d}".repeat(30);
	let overlong = "y".repeat(60);
	let record_list = [
		script::timed(0, script::run_started(Some((14, 40)))),
		script::timed(
			0,
			script::started_with(1, "build", &["cargo", &long_command]),
		),
		script::timed(0, script::started(2, "test")),
		script::timed(10, script::output(1, "plain line")),
		script::timed(20, script::output(1, "tab\tseparated")),
		script::timed(30, script::output(1, &wide)),
		script::timed(
			40,
			script::output_byte_record(1, b"\x1b[31mred\x1b[0m text"),
		),
		script::timed(50, script::output(1, &overlong)),
		script::timed(60, script::output(2, "running 3 tests")),
		script::timed(70, script::partial(2, "Building 3/8")),
	];
	for record in &record_list {
		let _frame = tty.apply(record);
	}
	let frame = frame_text(tty.redraw_live());
	let row_list: Vec<String> = frame
		.split("\r\n")
		.map(|row| row.escape_default().to_string())
		.collect();
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!("tty_redraw_frame", row_list.join("\n"));
	});
}

#[test]
fn redraw_live_without_live_region_draws_nothing() {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	assert_eq!(tty.redraw_live(), Frame::default());
}

#[test]
fn redraw_after_erase_live_erases_nothing_above() {
	let mut tty = started_tty();
	let _frame = tty.erase_live();
	let text = frame_text(tty.apply(&script::info()));
	assert!(text.starts_with("\x1b[34m\x1b[1mINFO"), "{text:?}");
}
