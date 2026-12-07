use std::future;
use std::task::{Context, Poll};

use tokio::signal::unix::Signal as UnixSignal;

use super::{Interrupt, InterruptStream};
use crate::runner::LocalFuture;

pub(super) struct SignalStream(Vec<(UnixSignal, Interrupt)>);

impl SignalStream {
	pub(super) const fn new(listener_list: Vec<(UnixSignal, Interrupt)>) -> Self {
		Self(listener_list)
	}

	fn poll_next(&mut self, context: &mut Context<'_>) -> Poll<Option<Interrupt>> {
		self.0
			.iter_mut()
			.find_map(|entry| match entry.0.poll_recv(context) {
				Poll::Ready(received) => Some(received.map(|()| entry.1)),
				Poll::Pending => None,
			})
			.map_or(Poll::Pending, Poll::Ready)
	}
}

impl InterruptStream for SignalStream {
	fn next(&mut self) -> LocalFuture<'_, Option<Interrupt>> {
		Box::pin(future::poll_fn(move |context| self.poll_next(context)))
	}
}
