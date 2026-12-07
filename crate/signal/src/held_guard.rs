use std::any::Any;
use std::fmt::{self, Debug, Formatter};

use proc::{Guard, LocalFuture, Session};
use ui::{Label, Prose};

pub struct HeldGuard {
	_held: Box<dyn Any>,
	label: Label,
}

impl HeldGuard {
	pub fn new<Held>(label: Label, held: Held) -> Self
	where
		Held: Any,
	{
		Self {
			_held: Box::new(held),
			label,
		}
	}
}

impl Debug for HeldGuard {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("HeldGuard")
			.field("label", &self.label)
			.finish_non_exhaustive()
	}
}

impl Guard for HeldGuard {
	fn label(&self) -> Label {
		self.label.clone()
	}

	fn release<'release>(
		self: Box<Self>,
		_session: &'release Session<'_>,
	) -> LocalFuture<'release, Result<(), Prose>> {
		drop(self);
		Box::pin(async { Ok(()) })
	}
}
