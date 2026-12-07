use rustix::io::Result;
use rustix::process::{Pid, Signal as RawSignal, kill_process};

use crate::runner::Signal;

pub(super) fn deliver(target: Pid, signal: Signal) -> Result<()> {
	kill_process(target, raw_signal(signal))
}

pub(super) const fn raw_signal(signal: Signal) -> RawSignal {
	match signal {
		Signal::Interrupt => RawSignal::INT,
		Signal::Kill => RawSignal::KILL,
		Signal::Terminate => RawSignal::TERM,
	}
}
