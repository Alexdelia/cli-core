use std::time::Duration;

use app::Environment;
use proc::{LocalFuture, Session};
use ui::Label;
use ui::resource::Command;

use crate::{Probe, Status};

#[derive(Debug)]
pub(crate) struct ScriptedProbe {
	command: Option<Command>,
	cost: Duration,
	label: Label,
	status: Status,
}

impl ScriptedProbe {
	pub(crate) const fn new(label: Label, status: Status) -> Self {
		Self {
			command: None,
			cost: Duration::ZERO,
			label,
			status,
		}
	}

	pub(crate) fn with_command(mut self, argv: &[&str]) -> Self {
		self.command = Some(Command::from(argv));
		self
	}

	pub(crate) const fn with_cost(mut self, cost: Duration) -> Self {
		self.cost = cost;
		self
	}
}

impl Probe for ScriptedProbe {
	fn command(&self) -> Option<Command> {
		self.command.clone()
	}

	fn label(&self) -> Label {
		self.label.clone()
	}

	fn status<'session>(
		&'session self,
		session: &'session Session<'_>,
		_: &'session Environment,
	) -> LocalFuture<'session, Status> {
		Box::pin(async move {
			session.clock().sleep(self.cost).await;
			self.status.clone()
		})
	}
}
