use std::path::Path;

use super::event_file::write_event_file;
use crate::console::Mode;
use crate::event::{TaskOutcome, TerminalSize, encode};
use crate::event_log::render_run;
use crate::glyph::GlyphMode;
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{MARKUP, PLAIN, TTY};
use crate::test_support::screen::history_in;
use crate::test_support::script;

const SIZE: TerminalSize = TerminalSize { cols: 40, rows: 6 };
const NERD: Mode = Mode {
	glyph: GlyphMode::Nerd,
	..TTY
};

fn replayed(dir: &Path, mode: Mode, size: Option<(u16, u16)>) -> String {
	let mut replay = captured(size);
	render_run(dir, &mut replay.stdio, mode, false, &|| false).unwrap();
	assert_eq!(replay.err.text().unwrap(), "");
	replay.out.text().unwrap()
}

fn screen(dir: &Path, mode: Mode) -> Vec<String> {
	let text = replayed(dir, mode, Some((SIZE.rows, SIZE.cols)));
	history_in(SIZE, text.as_bytes()).unwrap()
}

#[test]
fn one_log_replays_in_every_mode() {
	let tmp = tempfile::tempdir().unwrap();
	let line_list = [
		script::run_started(None),
		script::started(0, "build"),
		script::finished(0, TaskOutcome::Passed, 340),
		script::summary(TaskOutcome::Passed, 1, 1, 340),
	]
	.iter()
	.map(encode)
	.collect::<Vec<_>>();
	write_event_file(tmp.path(), &line_list);
	assert_eq!(
		replayed(tmp.path(), PLAIN, None),
		"OK build 340ms\nOK 1|0/1 340ms\n"
	);
	assert_eq!(
		replayed(tmp.path(), MARKUP, None),
		"{outcome}OK{/} {label}build{/} {duration}340ms{/}\n{outcome}OK{/} {tally}1{/}{separator}|{/}{tally}0{/}{separator}/{/}{tally}1{/} {duration}340ms{/}\n"
	);
	assert_eq!(
		screen(tmp.path(), TTY),
		["OK   build      340ms", "OK   1|0/1      340ms"]
	);
	assert_eq!(
		screen(tmp.path(), NERD),
		["\u{f058} build 340ms", "\u{f058} 1|0/1 340ms"]
	);
}
