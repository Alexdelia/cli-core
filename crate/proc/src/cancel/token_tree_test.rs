use super::token_tree::TokenTree;
use crate::error::ProcError;
use crate::runner::Signal;
use crate::signal_source::Interrupt;

#[test]
fn first_interrupt_cancels_run_and_second_kill() {
	let tree = TokenTree::new();
	assert_eq!(tree.forwarded(), Signal::Terminate);
	tree.interrupt(Interrupt::Hangup);
	assert!(tree.run().is_cancelled());
	assert!(!tree.kill().is_cancelled());
	tree.interrupt(Interrupt::Interrupt);
	assert!(tree.kill().is_cancelled());
	assert_eq!(tree.first(), Some(Interrupt::Hangup));
	assert_eq!(tree.forwarded(), Signal::Terminate);
}

#[test]
fn release_phase_survives_first_interrupt_until_second() {
	let tree = TokenTree::new();
	tree.enter_release_phase();
	tree.interrupt(Interrupt::Interrupt);
	assert!(tree.run().is_cancelled());
	assert_eq!(tree.proceed(), Ok(()));
	tree.interrupt(Interrupt::Interrupt);
	assert_eq!(tree.proceed(), Err(ProcError::Cancelled));
	assert_eq!(tree.first(), Some(Interrupt::Interrupt));
}

#[test]
fn kill_cancels_run() {
	let tree = TokenTree::new();
	tree.kill().cancel();
	assert!(tree.active().is_cancelled());
}
