use std::cell::Cell;

use tokio::task::yield_now;

use crate::runner::LocalFuture;

pub(crate) fn until<'until>(done: impl Fn() -> bool + 'until) -> LocalFuture<'until, ()> {
	Box::pin(async move {
		while !done() {
			yield_now().await;
		}
	})
}

pub(crate) fn ending<'until, T>(
	ended: &'until Cell<bool>,
	task: impl Future<Output = T> + 'until,
) -> LocalFuture<'until, T>
where
	T: 'until,
{
	Box::pin(async move {
		let value = task.await;
		ended.set(true);
		value
	})
}
