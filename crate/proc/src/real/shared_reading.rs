use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use tokio::task::yield_now;

#[derive(Clone)]
struct Reading<T> {
	entry_list: Arc<[T]>,
	number: u64,
}

pub(super) struct SharedReading<T> {
	begun_count: AtomicU64,
	last: Mutex<Option<Reading<T>>>,
}

impl<T: Send + Sync> SharedReading<T> {
	fn answer(&self, question: u64, read: impl FnOnce() -> Vec<T>) -> Arc<[T]> {
		let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
		if let Some(reading) = last.as_ref().filter(|reading| reading.number > question) {
			return Arc::clone(&reading.entry_list);
		}
		let number = self
			.begun_count
			.fetch_add(1, Ordering::SeqCst)
			.saturating_add(1);
		let entry_list: Arc<[T]> = read().into();
		*last = Some(Reading {
			entry_list: Arc::clone(&entry_list),
			number,
		});
		entry_list
	}

	pub(super) fn ask(&self, read: impl FnOnce() -> Vec<T>) -> Arc<[T]> {
		self.answer(self.begun_count.load(Ordering::SeqCst), read)
	}

	pub(super) async fn ask_together(&self, read: impl FnOnce() -> Vec<T> + Send) -> Arc<[T]> {
		let question = self.begun_count.load(Ordering::SeqCst);
		yield_now().await;
		self.answer(question, read)
	}

	pub(super) const fn new() -> Self {
		Self {
			begun_count: AtomicU64::new(0),
			last: Mutex::new(None),
		}
	}
}
