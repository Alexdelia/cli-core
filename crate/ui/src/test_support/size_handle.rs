use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::event::TerminalSize;

#[derive(Clone, Debug, Default)]
pub struct SizeHandle(Arc<Mutex<Option<TerminalSize>>>);

impl SizeHandle {
	#[must_use]
	pub fn get(&self) -> Option<TerminalSize> {
		*self.size()
	}

	#[must_use]
	pub fn new(size: Option<TerminalSize>) -> Self {
		Self(Arc::new(Mutex::new(size)))
	}

	pub fn set(&self, size: Option<TerminalSize>) {
		*self.size() = size;
	}

	fn size(&self) -> MutexGuard<'_, Option<TerminalSize>> {
		self.0.lock().unwrap_or_else(PoisonError::into_inner)
	}
}
