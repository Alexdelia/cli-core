use rustix::io::Errno;

use crate::runner::{Child, LocalFuture, Signal};

pub(super) fn is_everything_gone_at(child: &mut dyn Child, signal: Signal) -> bool {
	let is_group_gone = is_group_gone_at(child, signal);
	!child.terminate_leftover() && is_group_gone
}

pub(super) fn is_group_gone_at(child: &mut dyn Child, signal: Signal) -> bool {
	child.signal(signal).err().is_some_and(|error| {
		tracing::debug!("cannot send {signal:?} to the process group: {error}");
		Errno::from_io_error(&error) == Some(Errno::SRCH)
	})
}

pub(super) fn is_still_stopping(child: &dyn Child) -> bool {
	child.group_alive() || child.leftover_alive()
}

pub(super) fn stops_what_is_new(child: &mut dyn Child) -> LocalFuture<'_, bool> {
	Box::pin(async move {
		child.session_noted(Signal::Terminate).await;
		child.terminate_leftover()
	})
}
