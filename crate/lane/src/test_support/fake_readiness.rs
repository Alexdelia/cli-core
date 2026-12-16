use std::collections::BTreeMap;
use std::future::poll_fn;
use std::mem::take;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Poll, Waker};

use futures::future::LocalBoxFuture;

use crate::Readiness;
use crate::scheduler::{ReadinessError, ReadinessProbe};

#[derive(Debug, Default)]
struct EntryState {
	entered: bool,
	entered_waker_list: Vec<Waker>,
	result: Option<Result<Readiness, ReadinessError>>,
	result_waker_list: Vec<Waker>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct FakeReadinessProbe {
	entry_map: Arc<Mutex<BTreeMap<String, EntryState>>>,
}

impl FakeReadinessProbe {
	pub(crate) fn fail(&self, label: &str, reason: &str) {
		self.set_result(label, Err(ReadinessError::Failed(reason.to_owned())));
	}

	#[must_use]
	pub(crate) fn new() -> Self {
		Self::default()
	}

	pub(crate) fn release(&self, label: &str) {
		self.set_result(label, Ok(Readiness::ready(label)));
	}

	fn set_result(&self, label: &str, result: Result<Readiness, ReadinessError>) {
		let waker_list = {
			let mut entry_map = lock_map(&self.entry_map);
			let entry = entry_map.entry(label.to_owned()).or_default();
			entry.result = Some(result);
			let waker_list = take(&mut entry.result_waker_list);
			drop(entry_map);
			waker_list
		};
		for waker in waker_list {
			waker.wake();
		}
	}

	pub(crate) async fn wait_entered(&self, label: &str) {
		poll_fn(|context| {
			let mut entry_map = lock_map(&self.entry_map);
			let entry = entry_map.entry(label.to_owned()).or_default();
			let poll = if entry.entered {
				Poll::Ready(())
			} else {
				entry.entered_waker_list.push(context.waker().clone());
				Poll::Pending
			};
			drop(entry_map);
			poll
		})
		.await;
	}
}

impl ReadinessProbe for FakeReadinessProbe {
	fn wait(&self, readiness: Readiness) -> LocalBoxFuture<'_, Result<Readiness, ReadinessError>> {
		let label = readiness.label().to_owned();
		Box::pin(async move {
			poll_fn(|context| {
				let entered_waker_list = {
					let mut entry_map = lock_map(&self.entry_map);
					let entry = entry_map.entry(label.clone()).or_default();
					let entered_waker_list = if entry.entered {
						Vec::new()
					} else {
						entry.entered = true;
						take(&mut entry.entered_waker_list)
					};
					drop(entry_map);
					entered_waker_list
				};
				for waker in entered_waker_list {
					waker.wake();
				}
				let result = {
					let mut entry_map = lock_map(&self.entry_map);
					let entry = entry_map.entry(label.clone()).or_default();
					let result = if let Some(result) = entry.result.clone() {
						Some(result)
					} else {
						entry.result_waker_list.push(context.waker().clone());
						None
					};
					drop(entry_map);
					result
				};
				result.map_or(Poll::Pending, Poll::Ready)
			})
			.await
		})
	}
}

fn lock_map<Value>(map: &Mutex<Value>) -> MutexGuard<'_, Value> {
	map.lock().unwrap_or_else(PoisonError::into_inner)
}
