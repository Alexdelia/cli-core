use super::Signal;

#[test]
fn signal_number_is_the_unix_one() {
	assert_eq!(Signal::Interrupt.number(), 2_i32);
	assert_eq!(Signal::Terminate.number(), 15_i32);
	assert_eq!(Signal::Kill.number(), 9_i32);
}
