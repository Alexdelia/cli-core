use std::cell::RefCell;

use super::Guard;

#[derive(Default)]
pub(crate) struct GuardList(RefCell<Vec<Box<dyn Guard>>>);

impl GuardList {
	pub(crate) fn pop(&self) -> Option<Box<dyn Guard>> {
		self.0.borrow_mut().pop()
	}

	pub(crate) fn push(&self, guard: Box<dyn Guard>) {
		self.0.borrow_mut().push(guard);
	}
}
