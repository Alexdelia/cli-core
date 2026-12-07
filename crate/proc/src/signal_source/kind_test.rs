use super::Interrupt;
use crate::runner::Signal;

#[test]
fn interrupt_number_is_the_unix_one() {
	assert_eq!(Interrupt::Interrupt.number(), 2_i32);
	assert_eq!(Interrupt::Terminate.number(), 15_i32);
	assert_eq!(Interrupt::Hangup.number(), 1_i32);
}

#[test]
fn only_interrupt_is_forwarded_as_itself() {
	assert_eq!(Interrupt::Interrupt.forwarded(), Signal::Interrupt);
	assert_eq!(Interrupt::Terminate.forwarded(), Signal::Terminate);
	assert_eq!(Interrupt::Hangup.forwarded(), Signal::Terminate);
}
