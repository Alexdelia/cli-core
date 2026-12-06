use std::io;

use futures::future::LocalBoxFuture;

use crate::{Budget, Grant};

pub(crate) const REFUSED_WEIGHT: u32 = 9;

pub(crate) struct FailingBudget;

impl Budget for FailingBudget {
	fn acquire(&self, weight: u32) -> LocalBoxFuture<'_, io::Result<Grant>> {
		Box::pin(async move {
			if weight >= REFUSED_WEIGHT {
				Err(io::Error::other("budget refused"))
			} else {
				Ok(Grant::holding(()))
			}
		})
	}
}
