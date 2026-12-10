use std::ffi::OsStr;
use std::future;

use app::Environment;
use proc::{LocalFuture, Session};
use ui::{Label, Prose, prose};

use crate::{Probe, Status, is_on_path};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Executable {
	pub help: Prose,
	pub name: Label,
}

impl Executable {
	pub(crate) fn located(&self, path: &OsStr) -> Status {
		if is_on_path(path, self.name.as_str()) {
			Status::Ok
		} else {
			Status::Missing {
				help: self.help.clone(),
				prose: prose!("not on PATH"),
			}
		}
	}
}

impl Probe for Executable {
	fn label(&self) -> Label {
		self.name.clone()
	}

	fn status<'session>(
		&'session self,
		_: &'session Session<'_>,
		env: &'session Environment,
	) -> LocalFuture<'session, Status> {
		Box::pin(future::ready(self.located(&env.path)))
	}
}
