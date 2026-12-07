use rustix::io::{Errno, Result};
use rustix::process::{Pid, Signal as RawSignal, kill_process};

use crate::runner::Signal;

pub(super) fn deliver(target: Pid, signal: Signal) -> Result<()> {
	raw_signal(signal).map_or_else(Err, |number| kill_process(target, number))
}

pub(super) fn raw_signal(signal: Signal) -> Result<RawSignal> {
	RawSignal::from_named_raw(signal.number()).ok_or(Errno::INVAL)
}
