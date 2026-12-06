use std::sync::{Arc, Mutex, PoisonError};

use crate::event::FollowEnd;

#[derive(Clone, Debug, Default)]
pub(crate) struct FollowedEnd(Arc<Mutex<Option<FollowEnd>>>);

impl FollowedEnd {
	pub(crate) fn read(&self) -> FollowEnd {
		self.0
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.clone()
			.unwrap_or(FollowEnd::Gone)
	}

	pub(crate) fn record(&self, end: FollowEnd) {
		let mut worst = self.0.lock().unwrap_or_else(PoisonError::into_inner);
		*worst = Some(match worst.take() {
			Some(current) => current.worse(end),
			None => end,
		});
	}
}
