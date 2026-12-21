use crate::event::TerminalSize;
use crate::live_board::LiveBoard;
use crate::piece::Piece;
use crate::shown_text::ShownText;
use crate::styled_line::StyledLine;
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::tone::Tone;

fn line(text: &str) -> StyledLine {
	StyledLine {
		piece_list: vec![Piece::Shown(ShownText::plain(text))],
		tone: Tone::Normal,
	}
}

#[test]
fn draw_writes_serialized_lines_with_autowrap_off_and_no_trailing_newline() {
	let mut captured = captured(Some((20, 80)));
	let mut board = LiveBoard::new();
	let line_list = [line("first"), line("second")];
	let size = captured.stdio.terminal().size;
	board
		.draw(&mut captured.stdio, PLAIN, &line_list, size)
		.expect("draw");
	assert_eq!(
		captured.out.text().expect("out"),
		"\x1b[?7lfirst\r\nsecond\x1b[?7h"
	);
}

#[test]
fn redraw_erases_previous_height_and_replaces_block() {
	let mut captured = captured(Some((20, 80)));
	let mut board = LiveBoard::new();
	let first = [line("first"), line("second")];
	board
		.draw(&mut captured.stdio, PLAIN, &first, Some(size()))
		.expect("first");
	let next = [line("next")];
	board
		.draw(&mut captured.stdio, PLAIN, &next, Some(size()))
		.expect("second");
	assert_eq!(
		captured.out.text().expect("out"),
		"\x1b[?7lfirst\r\nsecond\x1b[?7h\x1b[1F\x1b[J\x1b[?7lnext\x1b[?7h"
	);
}

#[test]
fn draw_cuts_lines_to_terminal_width() {
	let mut captured = captured(Some((20, 4)));
	let size = captured.stdio.terminal().size;
	let mut board = LiveBoard::new();
	let long = [line("abcdefghij")];
	board
		.draw(&mut captured.stdio, PLAIN, &long, size)
		.expect("draw");
	let text = captured.out.text().expect("out");
	assert!(!text.contains("abcdefghij"), "{text:?}");
	assert!(text.starts_with("\x1b[?7l"), "{text:?}");
}

#[test]
fn draw_without_size_does_not_cut() {
	let mut captured = captured(Some((20, 4)));
	let mut board = LiveBoard::new();
	let long = [line("abcdefghij")];
	board
		.draw(&mut captured.stdio, PLAIN, &long, None)
		.expect("draw");
	assert!(captured.out.text().expect("out").contains("abcdefghij"));
}

#[test]
fn empty_draw_erases_previous_block() {
	let mut captured = captured(Some((20, 80)));
	let mut board = LiveBoard::new();
	board
		.draw(&mut captured.stdio, PLAIN, &[line("first")], Some(size()))
		.expect("first");
	board
		.draw(&mut captured.stdio, PLAIN, &[], Some(size()))
		.expect("empty");
	assert_eq!(
		captured.out.text().expect("out"),
		"\x1b[?7lfirst\x1b[?7h\r\x1b[J"
	);
}

#[test]
fn erase_clears_block_and_is_idempotent() {
	let mut captured = captured(Some((20, 80)));
	let mut board = LiveBoard::new();
	board
		.draw(&mut captured.stdio, PLAIN, &[line("first")], Some(size()))
		.expect("first");
	board.erase(&mut captured.stdio).expect("erase");
	assert_eq!(
		captured.out.text().expect("out"),
		"\x1b[?7lfirst\x1b[?7h\r\x1b[J"
	);
	board.erase(&mut captured.stdio).expect("erase again");
	assert_eq!(
		captured.out.text().expect("out"),
		"\x1b[?7lfirst\x1b[?7h\r\x1b[J"
	);
}

#[test]
fn finish_moves_below_final_frame_and_keeps_contents() {
	let mut captured = captured(Some((20, 80)));
	let mut board = LiveBoard::new();
	board
		.draw(&mut captured.stdio, TTY, &[line("first")], Some(size()))
		.expect("draw");
	board.finish(&mut captured.stdio).expect("finish");
	let text = captured.out.text().expect("out");
	assert!(text.ends_with("\x1b[?7h\r\n"), "{text:?}");
	assert!(text.contains("first"), "{text:?}");
}

#[test]
fn finish_without_a_drawn_block_writes_nothing() {
	let mut captured = captured(Some((20, 80)));
	let board = LiveBoard::new();
	board.finish(&mut captured.stdio).expect("finish");
	assert_eq!(captured.out.text().expect("out"), "");
}

fn size() -> TerminalSize {
	TerminalSize { cols: 80, rows: 20 }
}
