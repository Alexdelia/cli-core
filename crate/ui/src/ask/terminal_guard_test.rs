use std::sync::Arc;

use rustix::termios::tcgetattr;

use super::drawn_frame::DrawnFrame;
use super::saved_termios::SavedTermios;
use super::terminal_guard::TerminalGuard;
use crate::test_support::pseudo_terminal::pseudo_terminal;
use crate::test_support::shared_buffer::SharedBuffer;
use crate::test_support::termios_mode::{is_cooked, switch_to_raw};

#[test]
fn guard_restores_termios_on_drop() {
	let terminal = pseudo_terminal();
	let saved = tcgetattr(terminal.slave()).unwrap();
	assert!(is_cooked(terminal.slave()));
	let out = SharedBuffer::default();
	let kept = SavedTermios::save(terminal.slave()).unwrap();
	let guard = TerminalGuard::new(&kept, Arc::default(), out.clone());
	switch_to_raw(terminal.slave());
	drop(guard);
	assert_eq!(
		tcgetattr(terminal.slave()).unwrap().local_modes,
		saved.local_modes
	);
	assert_eq!(out.text().unwrap(), "\r\x1b[J\x1b[?7h\x1b[?25h");
}

#[test]
fn guard_erases_every_row_drawn() {
	let terminal = pseudo_terminal();
	let out = SharedBuffer::default();
	let frame = Arc::new(DrawnFrame::default());
	frame.set_row(3);
	let kept = SavedTermios::save(terminal.slave()).unwrap();
	drop(TerminalGuard::new(&kept, Arc::clone(&frame), out.clone()));
	assert_eq!(out.text().unwrap(), "\x1b[3A\r\x1b[J\x1b[?7h\x1b[?25h");
	assert!(frame.is_abandoned());
}
