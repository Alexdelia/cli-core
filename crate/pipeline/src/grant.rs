use std::any::Any;

#[derive(Debug)]
pub struct Grant {
	_guard: Box<dyn Any>,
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
			_guard: Box::new(guard),
			held,
		}
	}
}
