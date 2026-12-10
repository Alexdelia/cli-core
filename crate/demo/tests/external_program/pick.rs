use std::ops::RangeInclusive;

use proc::test_support::live_terminal::{LiveTerminal, TerminalRun};
use ui::TerminalSize;
use ui::test_support::screen::history_in;

use crate::exit_code::{INTERRUPTED_EXIT, PASSED_EXIT, TERMINATED_EXIT};
use crate::scratch::Scratch;
use crate::terminal_fixture::{ESC, TERMINAL_SIZE, holds};

const NARROW_SIZE: TerminalSize = TerminalSize { rows: 24, cols: 30 };
const CTRL_C: &[u8] = b"\x03";
const ENTER: &[u8] = b"\r";
const COLOR_CARET: &str = "\x1b[7m \x1b[0m";
const CURSOR_HIDDEN: &[u8] = b"\x1b[?25l";
const CURSOR_SHOWN: &[u8] = b"\x1b[?25h";
const AUTOWRAP_OFF: &[u8] = b"\x1b[?7l";
const AUTOWRAP_ON: &[u8] = b"\x1b[?7h";
const RUN_ID_TAIL: &[u8] = b"_exec_";
const NEW_LINE: u8 = b'\n';
const SEQUENCE_FINAL: RangeInclusive<u8> = 0x40..=0x7e;

async fn with_run_list(command_list: &[&str]) -> Scratch {
	let scratch = Scratch::new();
	for command in command_list {
		let demo = scratch.terminal_demo(["exec", "--", command]);
		let _run = LiveTerminal::start(&demo, TERMINAL_SIZE)
			.unwrap()
			.finish()
			.await
			.unwrap();
	}
	scratch
}

async fn picking(scratch: &Scratch, size: TerminalSize) -> LiveTerminal {
	let mut terminal =
		LiveTerminal::start_answering(&scratch.terminal_demo(["replay"]), size).unwrap();
	terminal
		.read_until(|screen| holds(screen, CURSOR_HIDDEN))
		.await
		.unwrap();
	terminal.until_raw().await.unwrap();
	terminal
}

async fn typed(terminal: &mut LiveTerminal, query: &str, caret: &str) {
	let mut drawn_query = String::new();
	for key in query.chars() {
		drawn_query.push(key);
		terminal.press(key.to_string().as_bytes()).unwrap();
		let drawn = format!("{drawn_query}{caret}");
		terminal
			.read_until(|screen| holds(screen, drawn.as_bytes()))
			.await
			.unwrap();
		terminal.until_raw().await.unwrap();
	}
}

fn last_at(screen: &[u8], needle: &[u8]) -> Option<usize> {
	screen
		.windows(needle.len())
		.rposition(|window| window == needle)
}

fn first_item_row(screen: &[u8]) -> Option<String> {
	let row = screen.split(|&byte| byte == NEW_LINE).nth(1)?;
	let mut text = Vec::new();
	let mut byte_iter = row.iter();
	while let Some(&byte) = byte_iter.next() {
		if byte == ESC {
			let _bracket = byte_iter.next();
			let _final = byte_iter
				.by_ref()
				.find(|code| SEQUENCE_FINAL.contains(code));
		} else {
			text.push(byte);
		}
	}
	String::from_utf8(text).ok()
}

fn blank(size: TerminalSize, run: &TerminalRun) -> bool {
	history_in(size, &run.screen)
		.unwrap()
		.iter()
		.all(String::is_empty)
}

fn assert_restored(size: TerminalSize, run: &TerminalRun) {
	let screen = String::from_utf8_lossy(&run.screen);
	assert!(run.cooked, "{screen:?}");
	assert!(
		last_at(&run.screen, AUTOWRAP_ON) > last_at(&run.screen, AUTOWRAP_OFF),
		"{screen:?}"
	);
	assert!(
		last_at(&run.screen, CURSOR_SHOWN) > last_at(&run.screen, CURSOR_HIDDEN),
		"{screen:?}"
	);
	assert!(blank(size, run), "{screen:?}");
}

#[tokio::test]
async fn pick_filters_and_enters() {
	let scratch = with_run_list(&["false", "true"]).await;
	let mut terminal = picking(&scratch, TERMINAL_SIZE).await;
	typed(&mut terminal, "ko", COLOR_CARET).await;
	terminal.press(ENTER).unwrap();
	let run = terminal.finish().await.unwrap();
	let screen = String::from_utf8_lossy(&run.screen);
	assert!(screen.contains("\x1b[1m\x1b[2mfalse\x1b[0m"), "{screen:?}");
	assert!(!screen.contains("\x1b[1m\x1b[2mtrue\x1b[0m"), "{screen:?}");
}

#[tokio::test]
async fn pick_esc_prints_nothing_exit_0() {
	let scratch = with_run_list(&["true"]).await;
	let terminal = picking(&scratch, TERMINAL_SIZE).await;
	terminal.press(&[ESC]).unwrap();
	let run = terminal.finish().await.unwrap();
	let screen = String::from_utf8_lossy(&run.screen);
	assert_eq!(run.code, Some(PASSED_EXIT), "{screen:?}");
	assert!(blank(TERMINAL_SIZE, &run), "{screen:?}");
}

#[tokio::test]
async fn narrow_pick_cuts_each_row_with_autowrap_off() {
	let scratch = with_run_list(&["true"]).await;
	let terminal = picking(&scratch, NARROW_SIZE).await;
	terminal.press(&[ESC]).unwrap();
	let run = terminal.finish().await.unwrap();
	let screen = String::from_utf8_lossy(&run.screen);
	assert_eq!(run.code, Some(PASSED_EXIT), "{screen:?}");
	assert!(!holds(&run.screen, RUN_ID_TAIL), "{screen:?}");
	assert!(
		last_at(&run.screen, AUTOWRAP_ON) > last_at(&run.screen, AUTOWRAP_OFF),
		"{screen:?}"
	);
	assert!(holds(&run.screen, AUTOWRAP_OFF), "{screen:?}");
	let item_row = first_item_row(&run.screen).unwrap();
	assert!(item_row.starts_with("> OK   20"), "{item_row:?}");
	assert_eq!(
		item_row.chars().count(),
		usize::from(NARROW_SIZE.cols),
		"{item_row:?}"
	);
}

#[tokio::test]
async fn pick_ctrl_c_exits_130_terminal_restored() {
	let scratch = with_run_list(&["true"]).await;
	let terminal = picking(&scratch, TERMINAL_SIZE).await;
	terminal.press(CTRL_C).unwrap();
	let run = terminal.finish().await.unwrap();
	assert_eq!(
		run.code,
		Some(INTERRUPTED_EXIT),
		"{:?}",
		String::from_utf8_lossy(&run.screen)
	);
	assert_restored(TERMINAL_SIZE, &run);
}

#[tokio::test]
async fn pick_sigterm_exits_143_terminal_restored() {
	let scratch = with_run_list(&["true"]).await;
	let terminal = picking(&scratch, TERMINAL_SIZE).await;
	terminal.terminate().unwrap();
	let run = terminal.finish().await.unwrap();
	assert_eq!(
		run.code,
		Some(TERMINATED_EXIT),
		"{:?}",
		String::from_utf8_lossy(&run.screen)
	);
	assert_restored(TERMINAL_SIZE, &run);
}
