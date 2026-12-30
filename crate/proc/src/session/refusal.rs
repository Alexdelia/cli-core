use std::io;

use ui::{Notice, prose, resource};

use crate::program::Program;
use crate::runner::{SpawnError, SpawnErrorKind, spawn_refusal_help, spawn_refusal_prose};

pub(super) struct Refusal {
	kind: SpawnErrorKind,
	notice: Notice,
}

impl Refusal {
	pub(super) fn cwd(program: &Program, error: &io::Error) -> Self {
		Self {
			kind: SpawnErrorKind::Other,
			notice: Notice::from(prose!(
				"cannot enter {}: {}",
				resource::path::file(program.cwd()),
				resource::io_error(error)
			)),
		}
	}

	pub(super) fn into_parts(self) -> (SpawnErrorKind, Notice) {
		(self.kind, self.notice)
	}

	pub(super) fn spawn(argv: &[String], error: &SpawnError) -> Self {
		Self {
			kind: error.kind,
			notice: Notice {
				help: spawn_refusal_help(error),
				prose: spawn_refusal_prose(argv, error),
			},
		}
	}
}
