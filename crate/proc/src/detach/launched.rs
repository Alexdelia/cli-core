use std::process::Child;
use std::sync::{Mutex, PoisonError};

#[derive(Debug)]
pub struct Launched {
	child: Option<Mutex<Child>>,
	fixed_exit: bool,
}

impl Launched {
	#[must_use]
	pub fn exited(&self) -> bool {
		self.child.as_ref().map_or(self.fixed_exit, |child| {
			!matches!(
				child
					.lock()
					.unwrap_or_else(PoisonError::into_inner)
					.try_wait(),
				Ok(None)
			)
		})
	}

	#[cfg(any(test, feature = "test-util"))]
	#[must_use]
	pub const fn gone() -> Self {
		Self {
			child: None,
			fixed_exit: true,
		}
	}

	pub(crate) const fn of(child: Child) -> Self {
		Self {
			child: Some(Mutex::new(child)),
			fixed_exit: false,
		}
	}

	#[cfg(any(test, feature = "test-util"))]
	#[must_use]
	pub const fn running() -> Self {
		Self {
			child: None,
			fixed_exit: false,
		}
	}
}
