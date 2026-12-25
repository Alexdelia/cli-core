use std::sync::Arc;

use tokio::sync::{Semaphore, SemaphorePermit};

pub(crate) const QUEUE_BYTE_LIMIT: usize = 64 * 1024 * 1024;

#[derive(Clone)]
pub(crate) struct QueueBudget {
	limit: usize,
	semaphore: Arc<Semaphore>,
}

pub(crate) struct QueuePermit {
	held: usize,
	semaphore: Arc<Semaphore>,
}

impl QueueBudget {
	pub(crate) fn new(limit: usize) -> Self {
		Self {
			limit,
			semaphore: Arc::new(Semaphore::new(limit)),
		}
	}

	pub(crate) fn release_all(&self) {
		self.semaphore.close();
	}

	pub(crate) fn reserve(&self, byte_count: usize) -> impl Future<Output = QueuePermit> + 'static {
		let count = permit_count(byte_count.min(self.limit));
		let semaphore = Arc::clone(&self.semaphore);
		async move {
			let held = semaphore.acquire_many(count).await.map_or(0, keep);
			QueuePermit { held, semaphore }
		}
	}

	pub(crate) fn reserve_now(&self, byte_count: usize) -> QueuePermit {
		let count = permit_count(byte_count.min(self.semaphore.available_permits()));
		QueuePermit {
			held: self.semaphore.try_acquire_many(count).map_or(0, keep),
			semaphore: Arc::clone(&self.semaphore),
		}
	}
}

impl Drop for QueuePermit {
	fn drop(&mut self) {
		self.semaphore.add_permits(self.held);
	}
}

fn keep(permit: SemaphorePermit<'_>) -> usize {
	let held = permit.num_permits();
	permit.forget();
	held
}

fn permit_count(byte_count: usize) -> u32 {
	u32::try_from(byte_count).unwrap_or(u32::MAX)
}
