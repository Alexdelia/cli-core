use std::pin::pin;

use clock::SystemClock;
use ui::test_support::run_input::at;

use crate::signal_source::SignalSource as _;
use crate::test_support::poll_once::poll_once;
use crate::test_support::scripted_interrupt::ScriptedInterrupt;

#[test]
fn interrupt_only_source_keeps_a_steady_window() {
	let clock = SystemClock::at(at(0));
	let mut stream = ScriptedInterrupt::new(Vec::new())
		.window_change(&clock)
		.unwrap();
	assert_eq!(poll_once(pin!(stream.next())), None);
}
