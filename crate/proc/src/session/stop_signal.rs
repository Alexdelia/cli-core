use rustix::io::Errno;

use crate::runner::{Child, Signal};

pub(super) fn is_group_gone_at(child: &mut dyn Child, signal: Signal) -> bool {
	child.signal(signal).err().is_some_and(|error| {
		tracing::debug!("cannot send {signal:?} to the process group: {error}");
		Errno::from_io_error(&error) == Some(Errno::SRCH)
	})
}

pub(super) fn is_still_stopping(child: &dyn Child) -> bool {
	child.group_alive() || child.leftover_alive()
}

pub(super) fn terminate_leftover(child: &mut dyn Child) -> bool {
	let is_group_gone = is_group_gone_at(child, Signal::Terminate);
	let is_reached = child.terminate_leftover();
	is_reached || !is_group_gone
}
