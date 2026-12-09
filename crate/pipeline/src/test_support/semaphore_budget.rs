use std::io;
use std::sync::Arc;

use futures::future::LocalBoxFuture;
use tokio::sync::Semaphore;

use crate::{Budget, Grant};

pub(crate) struct SemaphoreBudget {
	semaphore: Arc<Semaphore>,
}

impl SemaphoreBudget {
	pub(crate) fn available(&self) -> usize {
		self.semaphore.available_permits()
	}

	pub(crate) fn new(slot_count: usize) -> Self {
		Self {
			semaphore: Arc::new(Semaphore::new(slot_count)),
		}
	}
}

impl Budget for SemaphoreBudget {
	fn acquire(&self, weight: u32) -> LocalBoxFuture<'_, io::Result<Grant>> {
		let semaphore = Arc::clone(&self.semaphore);
		Box::pin(async move {
			let permit = semaphore.acquire_many_owned(weight).await.unwrap();
			Ok(Grant::holding_slots(permit, weight))
		})
	}
}
