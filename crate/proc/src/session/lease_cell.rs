use tokio::sync::watch;

#[derive(Default)]
pub(super) struct LeaseCell(watch::Sender<bool>);

impl LeaseCell {
	pub(super) fn release(&self) {
		let _: bool = self.0.send_replace(false);
	}

	pub(super) fn released(&self) -> impl Future<Output = ()> + 'static {
		let mut receiver = self.0.subscribe();
		async move {
			drop(receiver.wait_for(|taken| !taken).await);
		}
	}

	pub(super) fn try_take(&self) -> bool {
		!self.0.send_replace(true)
	}
}
