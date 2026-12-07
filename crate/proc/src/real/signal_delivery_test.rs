use rustix::process::Signal as RawSignal;

use super::signal_delivery::raw_signal;
use crate::runner::Signal;

#[test]
fn every_signal_maps_to_its_raw_number() {
	assert_eq!(raw_signal(Signal::Interrupt), Ok(RawSignal::INT));
	assert_eq!(raw_signal(Signal::Kill), Ok(RawSignal::KILL));
	assert_eq!(raw_signal(Signal::Terminate), Ok(RawSignal::TERM));
}
