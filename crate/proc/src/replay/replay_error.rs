use std::io;

use ui::EventFileError;

#[derive(Debug)]
pub enum ReplayError {
	Decode { line: u64 },
	Read(io::Error),
	Schema { found: u32, expected: u32 },
}

impl From<EventFileError> for ReplayError {
	fn from(error: EventFileError) -> Self {
		match error {
			EventFileError::Read(source) => Self::Read(source),
			EventFileError::Decode { line } => Self::Decode { line },
			EventFileError::Schema { found, expected } => Self::Schema { found, expected },
		}
	}
}
