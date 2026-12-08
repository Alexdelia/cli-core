use std::io;

use proc::{SpawnError, SpawnErrorKind};

pub(crate) fn not_found() -> SpawnError {
	SpawnError {
		kind: SpawnErrorKind::NotFound,
		source: io::Error::from(io::ErrorKind::NotFound),
	}
}
