use super::AskError;
use super::abandoned_termios::AbandonedTermios;
use super::saved_termios::SavedTermios;
use crate::test_support::pseudo_terminal::pseudo_terminal;
use crate::test_support::termios_mode::{is_cooked, switch_to_raw};

#[test]
fn raw_mode_after_an_interrupted_prompt_is_undone_on_drop() {
	let terminal = pseudo_terminal();
	let mut abandoned = AbandonedTermios::new();
	let answer: Result<bool, _> = Err(AskError::Interrupted);
	abandoned.keep_if_interrupted(SavedTermios::save(terminal.slave()).unwrap(), &answer);
	switch_to_raw(terminal.slave());
	let later = SavedTermios::save(terminal.slave()).unwrap();
	abandoned.keep_if_interrupted(later, &answer);
	drop(abandoned);
	assert!(is_cooked(terminal.slave()));
}

#[test]
fn answered_prompt_leaves_the_terminal_alone() {
	let terminal = pseudo_terminal();
	let mut abandoned = AbandonedTermios::new();
	abandoned.keep_if_interrupted(SavedTermios::save(terminal.slave()).unwrap(), &Ok(true));
	switch_to_raw(terminal.slave());
	drop(abandoned);
	assert!(!is_cooked(terminal.slave()));
}
