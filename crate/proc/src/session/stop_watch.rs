use std::future;
use std::pin::Pin;
use std::time::Duration;

use clock::{Clock, Sleep};

use super::run_stop::RunStop;
use crate::runner::LocalFuture;

pub(super) struct StopWatch<'run> {
	asked: LocalFuture<'run, ()>,
	expired: Sleep,
	limit: Option<Duration>,
}

impl<'run> StopWatch<'run> {
	pub(super) fn asked(&mut self) -> Pin<&mut (dyn Future<Output = ()> + 'run)> {
		self.asked.as_mut()
	}

	pub(super) fn due(&mut self) -> LocalFuture<'_, RunStop> {
		Box::pin(async move {
			let stop = tokio::select! {
				biased;
				() = self.asked.as_mut() => RunStop::Stopped,
				() = self.expired.as_mut() => RunStop::TimedOut,
			};
			*self = Self::new(None, None);
			stop
		})
	}

	pub(super) fn new(limit: Option<Duration>, stopped: Option<LocalFuture<'run, ()>>) -> Self {
		Self {
			asked: stopped.unwrap_or_else(|| Box::pin(future::pending())),
			expired: Box::pin(future::pending()),
			limit,
		}
	}

	pub(super) fn spawned(&mut self, clock: &dyn Clock, started: Duration) {
		if let Some(limit) = self.limit {
			self.expired = clock.sleep_until(started.saturating_add(limit));
		}
	}
}
