use std::any::Any;

use crate::slot_release::announce_release;

#[derive(Debug)]
pub struct Grant {
	guard: Option<Box<dyn Any>>,
	held: u32,
}

impl Grant {
	#[must_use]
	pub const fn held(&self) -> u32 {
		self.held
	}

	#[must_use]
	pub fn holding<Guard>(guard: Guard) -> Self
	where
		Guard: Any,
	{
		Self::holding_slots(guard, 1)
	}

	#[must_use]
	pub fn holding_slots<Guard>(guard: Guard, held: u32) -> Self
	where
		Guard: Any,
	{
		Self {
			guard: Some(Box::new(guard)),
			held,
		}
	}
}

impl Drop for Grant {
	fn drop(&mut self) {
		drop(self.guard.take());
		if self.held > 0 {
			announce_release();
		}
	}
}
