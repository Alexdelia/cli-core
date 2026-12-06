use tokio::sync::watch;

#[derive(Clone, Debug)]
pub struct StopSignal {
	receiver: watch::Receiver<bool>,
}

#[derive(Debug)]
pub struct StopSwitch {
	sender: watch::Sender<bool>,
}

impl StopSignal {
	#[must_use]
	pub fn is_stopped(&self) -> bool {
		*self.receiver.borrow() || self.receiver.has_changed().is_err()
	}

	#[must_use]
	pub fn pair() -> (StopSwitch, Self) {
		let (sender, receiver) = watch::channel(false);
		(StopSwitch { sender }, Self { receiver })
	}

	pub async fn stopped(&self) {
		let mut receiver = self.receiver.clone();
		drop(receiver.wait_for(|stopped| *stopped).await);
	}
}

impl StopSwitch {
	pub fn stop(&self) {
		self.sender.send_modify(|stopped| *stopped = true);
	}
}
