use crate::core_theme::THEME;
use crate::glyph::GlyphMode;
use crate::projection::{Frame, Sink, Tty};
use crate::test_support::script;
use crate::test_support::solo::Solo;

pub(crate) fn stdout(text: String) -> Frame {
	Frame(vec![(Sink::Stdout, text)])
}

pub(crate) fn started_tty() -> Solo<Tty> {
	let mut tty = Solo::new(Tty::new(&THEME, GlyphMode::Ascii, true));
	tty.feed(&[script::timed(-100, script::run_started(Some((4, 40))))]);
	tty.feed(&[script::timed(-100, script::started(1, "build"))]);
	tty
}

pub(crate) fn timed_output(tty: &mut Solo<Tty>, millisecond: i64, text: &str) -> Frame {
	tty.apply(&script::timed(millisecond, script::output(1, text)))
}

pub(crate) fn timed_tick(tty: &mut Solo<Tty>, millisecond: i64) -> Frame {
	tty.apply(&script::timed(millisecond, script::tick(1)))
}

pub(crate) fn frame_text(frame: Frame) -> String {
	frame.0.into_iter().map(|(_, text)| text).collect()
}
