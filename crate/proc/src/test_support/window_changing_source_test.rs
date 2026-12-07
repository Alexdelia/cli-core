use std::pin::pin;
use std::time::Duration;

use clock::{Clock as _, ManualClock};
use ui::test_support::run_input::at;

use super::poll_once::poll_once;
use super::window_changing_source::WindowChangingSource;
use crate::signal_source::SignalSource as _;

#[test]
fn window_change_arrives_at_its_offset_then_ends() {
	let clock = ManualClock::at(at(0));
	let source = WindowChangingSource::new(vec![Duration::from_secs(2), Duration::from_secs(5)]);
	let mut stream = source.window_change(&clock).unwrap();
	assert_eq!(poll_once(pin!(stream.next())), Some(Some(())));
	assert_eq!(clock.elapsed(), Duration::from_secs(2));
	assert_eq!(poll_once(pin!(stream.next())), Some(Some(())));
	assert_eq!(clock.elapsed(), Duration::from_secs(5));
	assert_eq!(poll_once(pin!(stream.next())), Some(None));
}

#[test]
fn window_changing_source_listens_to_no_interrupt() {
	let clock = ManualClock::at(at(0));
	let mut stream = WindowChangingSource::new(Vec::new())
		.listen(&clock)
		.unwrap();
	assert_eq!(poll_once(pin!(stream.next())), Some(None));
}
