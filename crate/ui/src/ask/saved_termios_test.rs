use std::io;

use rustix::termios::tcgetattr;

use super::saved_termios::SavedTermios;
use crate::test_support::pseudo_terminal::pseudo_terminal;
use crate::test_support::termios_mode::{is_cooked, switch_to_raw};

#[test]
fn restore_undoes_a_later_raw_switch_each_time() {
	let terminal = pseudo_terminal();
	let cooked = tcgetattr(terminal.slave()).unwrap().local_modes;
	assert!(is_cooked(terminal.slave()));
	let saved = SavedTermios::save(terminal.slave()).unwrap();
	for _ in 0..2_u8 {
		switch_to_raw(terminal.slave());
		saved.restore();
		assert_eq!(tcgetattr(terminal.slave()).unwrap().local_modes, cooked);
	}
}

#[test]
fn input_that_is_not_a_terminal_is_refused() {
	let (reader, _writer) = io::pipe().unwrap();
	assert!(SavedTermios::save(reader).is_err());
}
