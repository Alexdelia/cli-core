use std::io;
use std::pin::pin;

use clock::Clock;
use futures::future::{Either, LocalBoxFuture, select};

use crate::retry_backoff::RetryBackoff;
use crate::slot_release::next_release;

pub(crate) fn until_taken<'this, Taken>(
	clock: &'this dyn Clock,
	mut attempt: impl FnMut() -> io::Result<Option<Taken>> + 'this,
) -> LocalBoxFuture<'this, io::Result<Taken>> {
	Box::pin(async move {
		let mut backoff = RetryBackoff::new();
		loop {
			let mut released = pin!(next_release());
			let _: bool = released.as_mut().enable();
			if let Some(taken) = attempt()? {
				return Ok(taken);
			}
			if let Either::Right(_) = select(released, clock.sleep(backoff.delay())).await {
				backoff.advance();
			}
		}
	})
}
