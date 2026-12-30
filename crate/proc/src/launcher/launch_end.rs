use std::ffi::OsStr;
use std::io;

use ui::{ChildExit, Prose};

use super::command_refusal::command_refusal;
use crate::runner::{SpawnError, SpawnErrorKind};
use crate::session::End;

pub(super) const ANSWER: i32 = 113;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchEnd {
	pub end: End,
	pub refusal: Option<Prose>,
}

impl LaunchEnd {
	pub(super) const fn answered() -> Self {
		Self {
			end: End::Exited(Some(ChildExit::Code(ANSWER))),
			refusal: None,
		}
	}

	pub(super) fn not_run(executable: &OsStr, error: io::Error) -> Self {
		let refused = SpawnError::from_io(error);
		Self {
			end: End::SpawnFailed(refused.kind),
			refusal: Some(command_refusal(executable, &refused)),
		}
	}

	pub(super) const fn refused(refusal: Prose) -> Self {
		Self {
			end: End::SpawnFailed(SpawnErrorKind::Other),
			refusal: Some(refusal),
		}
	}
}
