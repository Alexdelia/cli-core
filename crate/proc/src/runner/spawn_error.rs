use std::io;

use rustix::io::Errno;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpawnErrorKind {
	LauncherMissing,
	NotExecutable,
	NotFound,
	Other,
	Unrecorded,
}

#[derive(Debug)]
pub struct SpawnError {
	pub kind: SpawnErrorKind,
	pub source: io::Error,
}

impl SpawnError {
	#[must_use]
	pub fn from_io(source: io::Error) -> Self {
		let kind = match Errno::from_io_error(&source) {
			Some(Errno::NOENT) => SpawnErrorKind::NotFound,
			Some(Errno::ACCESS) => SpawnErrorKind::NotExecutable,
			_ => SpawnErrorKind::Other,
		};
		Self { kind, source }
	}

	#[must_use]
	pub const fn other(source: io::Error) -> Self {
		Self {
			kind: SpawnErrorKind::Other,
			source,
		}
	}
}
