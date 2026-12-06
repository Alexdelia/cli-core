use std::io;
use std::sync::Arc;

use futures::future::LocalBoxFuture;
use tokio::sync::Semaphore;

use crate::{Budget, Grant};

pub(crate) struct SemaphoreBudget {
	semaphore: Arc<Semaphore>,
	slot_count: u32,
}

impl SemaphoreBudget {
	pub(crate) fn available(&self) -> usize {
		self.semaphore.available_permits()
	}

	pub(crate) fn new(slot_count: usize) -> Self {
		Self {
			semaphore: Arc::new(Semaphore::new(slot_count)),
			slot_count: u32::try_from(slot_count).unwrap_or(u32::MAX),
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

	fn acquire_at_least<'this>(
		&'this self,
		min: u32,
		share: &'this dyn Fn() -> u32,
	) -> LocalBoxFuture<'this, io::Result<Grant>> {
		let semaphore = Arc::clone(&self.semaphore);
		Box::pin(async move {
			let mut permit = Arc::clone(&semaphore)
				.acquire_many_owned(min)
				.await
				.unwrap();
			let limit = self.slot_count.div_euclid(share().max(1)).max(min);
			let extra_count = u32::try_from(semaphore.available_permits())
				.unwrap_or(u32::MAX)
				.min(limit.saturating_sub(min));
			permit.merge(semaphore.try_acquire_many_owned(extra_count).unwrap());
			Ok(Grant::holding_slots(
				permit,
				min.saturating_add(extra_count),
			))
		})
	}
}
