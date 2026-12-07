use std::io;

use clock::SystemClock;
use ui::test_support::run_input::at;

use super::refused_interrupt::RefusedInterrupt;
use crate::signal_source::SignalSource as _;

#[test]
fn refused_interrupt_refuses_to_listen() {
	let clock = SystemClock::at(at(0));
	let error = RefusedInterrupt.listen(&clock).err().unwrap();
	assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}
