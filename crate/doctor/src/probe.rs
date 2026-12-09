use app::Environment;
use proc::{LocalFuture, Session};
use ui::Label;
use ui::resource::Command;

use crate::Status;

pub trait Probe {
	fn command(&self) -> Option<Command> {
		None
	}

	fn label(&self) -> Label;

	fn status<'session>(
		&'session self,
		session: &'session Session<'_>,
		env: &'session Environment,
	) -> LocalFuture<'session, Status>;
}
