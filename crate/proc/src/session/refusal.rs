use std::io;

use ui::{Prose, prose, resource};

use crate::program::Program;
use crate::runner::{SpawnError, SpawnErrorKind, spawn_refusal_prose};

pub(super) struct Refusal {
	kind: SpawnErrorKind,
	prose: Prose,
}

impl Refusal {
	pub(super) fn cwd(program: &Program, error: &io::Error) -> Self {
		Self {
			kind: SpawnErrorKind::Other,
			prose: prose!(
				"cannot enter {}: {}",
				resource::path::file(program.cwd()),
				resource::io_error(error)
			),
		}
	}

	pub(super) fn into_parts(self) -> (SpawnErrorKind, Prose) {
		(self.kind, self.prose)
	}

	pub(super) fn spawn(argv: &[String], error: &SpawnError) -> Self {
		Self {
			kind: error.kind,
			prose: spawn_refusal_prose(argv, error),
		}
	}
}
