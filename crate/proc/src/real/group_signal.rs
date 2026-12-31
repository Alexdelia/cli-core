use rustix::io::{Errno, Result};
use rustix::process::{Pid, Signal, kill_process, kill_process_group};

use crate::runner::Signal as ChildSignal;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SignalTarget {
	Group,
	Launcher,
}

pub(super) fn signal_group(group: Pid, signal: Signal, reaped: bool) -> Result<SignalTarget> {
	kill_process_group(group, signal)
		.map(|()| SignalTarget::Group)
		.or_else(|error| {
			if launcher_not_yet_in_session(error, reaped) {
				kill_process(group, signal).map(|()| SignalTarget::Launcher)
			} else {
				Err(error)
			}
		})
}

pub(super) fn launcher_not_yet_in_session(error: Errno, reaped: bool) -> bool {
	error == Errno::SRCH && !reaped
}

pub(super) fn sent(signal: ChildSignal, group: Pid, target: SignalTarget) {
	match target {
		SignalTarget::Group => tracing::debug!(?signal, pgid = group.as_raw_pid(), "signal sent"),
		SignalTarget::Launcher => tracing::debug!(
			?signal,
			pid = group.as_raw_pid(),
			"signal sent to the launcher before its session"
		),
	}
}
