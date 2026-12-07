use std::pin::pin;
use std::time::Duration;

use clock::{Clock as _, ManualClock};
use ui::test_support::run_input::at;

use super::poll_once::poll_once;
use super::scripted_interrupt::ScriptedInterrupt;
use crate::signal_source::{Interrupt, SignalSource as _};

#[test]
fn scripted_interrupt_arrives_at_its_offset_then_ends() {
	let clock = ManualClock::at(at(0));
	let mut stream = ScriptedInterrupt::new(vec![
		(Duration::from_secs(1), Interrupt::Interrupt),
		(Duration::from_secs(3), Interrupt::Hangup),
	])
	.listen(&clock)
	.unwrap();
	assert_eq!(
		poll_once(pin!(stream.next())),
		Some(Some(Interrupt::Interrupt))
	);
	assert_eq!(clock.elapsed(), Duration::from_secs(1));
	assert_eq!(
		poll_once(pin!(stream.next())),
		Some(Some(Interrupt::Hangup))
	);
	assert_eq!(clock.elapsed(), Duration::from_secs(3));
	assert_eq!(poll_once(pin!(stream.next())), Some(None));
}
