use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::{Path, PathBuf};

use ui::{Fragment, Prose, prose, resource};

use crate::runner::{SpawnError, SpawnErrorKind};

pub(super) const SETSID: &str = "setsid";

#[derive(Debug)]
pub(crate) struct LauncherRefusal {
	foreign: Option<PathBuf>,
}

impl LauncherRefusal {
	pub(super) const MISSING: Self = Self { foreign: None };

	pub(super) const fn foreign(path: PathBuf) -> Self {
		Self {
			foreign: Some(path),
		}
	}

	pub(super) fn into_error(self) -> SpawnError {
		SpawnError {
			kind: SpawnErrorKind::LauncherMissing,
			source: io::Error::new(io::ErrorKind::NotFound, self),
		}
	}

	pub(crate) fn of(error: &SpawnError) -> Option<&Self> {
		error.source.get_ref()?.downcast_ref()
	}

	pub(crate) fn prose(&self, command: &Fragment) -> Prose {
		let setsid = resource::command(&[SETSID]);
		self.foreign.as_deref().map_or_else(
			|| {
				prose!(
					"cannot run {}: no {} on PATH",
					command.clone(),
					setsid.clone()
				)
			},
			|path| {
				prose!(
					"cannot run {}: {} is not the {} of util-linux",
					command.clone(),
					resource::path::file(path),
					setsid.clone()
				)
			},
		)
	}
}

impl Display for LauncherRefusal {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		if let Some(path) = self.foreign.as_deref().map(Path::display) {
			write!(f, "{path} is not the {SETSID} of util-linux")
		} else {
			write!(f, "no {SETSID} on PATH")
		}
	}
}

impl Error for LauncherRefusal {}

pub(crate) fn launcher_help() -> Prose {
	prose!("install util-linux")
}
