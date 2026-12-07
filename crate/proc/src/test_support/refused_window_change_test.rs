use std::io;
use std::pin::pin;

use clock::SystemClock;
use ui::test_support::run_input::at;

use super::poll_once::poll_once;
use super::refused_window_change::RefusedWindowChange;
use crate::signal_source::SignalSource as _;

#[test]
fn refused_window_change_refuses_to_watch_the_window() {
	let clock = SystemClock::at(at(0));
	let error = RefusedWindowChange.window_change(&clock).err().unwrap();
	assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn refused_window_change_listens_to_no_interrupt() {
	let clock = SystemClock::at(at(0));
	let mut stream = RefusedWindowChange.listen(&clock).unwrap();
	assert_eq!(poll_once(pin!(stream.next())), Some(None));
}
