use std::io;

use rustix::io::{Errno, Result};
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

pub(super) fn sent_to_leader(signal: Signal, leader: Pid) {
	tracing::debug!(
		?signal,
		pid = leader.as_raw_pid(),
		"signal sent to the leader"
	);
}

pub(super) fn sent_to_leader_child(signal: Signal, child: Pid) {
	tracing::debug!(
		?signal,
		pid = child.as_raw_pid(),
		"signal sent to the leader's child"
	);
}

pub(super) fn signal_one(
	target: Option<Pid>,
	signal: Signal,
	sent: fn(Signal, Pid),
) -> io::Result<()> {
	target
		.ok_or(Errno::SRCH)
		.and_then(|pid| deliver(pid, signal).map(|()| sent(signal, pid)))
		.map_err(io::Error::from)
}
