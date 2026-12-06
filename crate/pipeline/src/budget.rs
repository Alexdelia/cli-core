use std::io;

use futures::future::LocalBoxFuture;

use crate::Grant;

pub trait Budget {
	fn acquire(&self, weight: u32) -> LocalBoxFuture<'_, io::Result<Grant>>;

	fn acquire_at_least<'this>(
		&'this self,
		min: u32,
		_share: &'this dyn Fn() -> u32,
	) -> LocalBoxFuture<'this, io::Result<Grant>> {
		self.acquire(min)
	}
}
