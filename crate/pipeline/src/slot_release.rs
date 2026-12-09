use tokio::sync::Notify;
use tokio::sync::futures::Notified;

static RELEASED: Notify = Notify::const_new();

pub(crate) fn announce_release() {
	RELEASED.notify_waiters();
}

pub(crate) fn next_release() -> Notified<'static> {
	RELEASED.notified()
}
