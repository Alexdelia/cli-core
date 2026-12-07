use jiff::Timestamp;
use tokio::sync::oneshot::{Receiver, Sender};

pub(super) struct HandOverRequest {
	at: Timestamp,
	ready: Sender<()>,
	release: Receiver<()>,
}

impl HandOverRequest {
	pub(super) const fn at(&self) -> Timestamp {
		self.at
	}

	pub(super) const fn new(at: Timestamp, ready: Sender<()>, release: Receiver<()>) -> Self {
		Self { at, ready, release }
	}

	pub(super) fn wait_released(self) {
		let _unreceived = self.ready.send(());
		let _released = self.release.blocking_recv();
	}
}
