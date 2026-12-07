use ui::{Label, Prose};

use crate::runner::LocalFuture;
use crate::session::Session;

pub trait Guard {
	fn label(&self) -> Label;

	fn release<'release>(
		self: Box<Self>,
		session: &'release Session<'_>,
	) -> LocalFuture<'release, Result<(), Prose>>;
}
