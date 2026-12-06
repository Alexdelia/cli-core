use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::FollowedEnd;
use crate::event::{FollowEnd, ReadyEnd};

#[derive(Clone, Debug, Default)]
pub(crate) struct ReadySeen {
	end: FollowedEnd,
	ready: Arc<AtomicBool>,
}

impl ReadySeen {
	pub(crate) fn end(&self) -> ReadyEnd {
		if self.is_ready() {
			ReadyEnd::Ready
		} else {
			ReadyEnd::Ended(self.end.read())
		}
	}

	pub(crate) fn is_ready(&self) -> bool {
		self.ready.load(Ordering::Relaxed)
	}

	pub(super) fn mark_ready(&self) {
		self.ready.store(true, Ordering::Relaxed);
	}

	pub(super) fn record(&self, end: FollowEnd) {
		self.end.record(end);
	}
}
