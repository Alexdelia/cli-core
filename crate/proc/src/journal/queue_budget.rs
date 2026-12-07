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
		let count = u32::try_from(byte_count.min(self.limit)).unwrap_or(u32::MAX);
		let semaphore = Arc::clone(&self.semaphore);
		async move {
			let held = semaphore.acquire_many(count).await.map_or(0, keep);
			QueuePermit { held, semaphore }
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
