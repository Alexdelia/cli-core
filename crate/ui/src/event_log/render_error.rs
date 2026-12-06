use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::event_file_error::EventFileError;
use crate::prose;
use crate::prose::Prose;
use crate::resource::{io_error, number, path};
use crate::run_file_name::EVENT_FILE_NAME;
use crate::serializer::plain_text;

#[derive(Clone, Debug)]
pub enum RenderError {
	Decode {
		event_file: PathBuf,
		line: u64,
	},
	Read {
		event_file: PathBuf,
		source: Arc<io::Error>,
	},
	Schema {
		expected: u32,
		found: u32,
		run: PathBuf,
	},
	Write(Arc<io::Error>),
}

impl RenderError {
	#[must_use]
	pub fn from_event_file(run: &Path, error: EventFileError) -> Self {
		match error {
			EventFileError::Decode { line } => Self::Decode {
				event_file: run.join(EVENT_FILE_NAME),
				line,
			},
			EventFileError::Read(source) => Self::Read {
				event_file: run.join(EVENT_FILE_NAME),
				source: Arc::new(source),
			},
			EventFileError::Schema { expected, found } => Self::Schema {
				expected,
				found,
				run: run.to_path_buf(),
			},
		}
	}

	#[must_use]
	pub fn is_broken_pipe(&self) -> bool {
		matches!(self.clone(), Self::Write(source) if source.kind() == io::ErrorKind::BrokenPipe)
	}

	#[must_use]
	pub fn prose(&self) -> Prose {
		match self.clone() {
			Self::Decode { event_file, line } => prose!(
				"invalid record at line {} of {}",
				number(line),
				path::file(&event_file)
			),
			Self::Read { event_file, source } => prose!(
				"cannot read the event log {}: {}",
				path::file(&event_file),
				io_error(&source)
			),
			Self::Schema {
				expected,
				found,
				run,
			} => prose!(
				"run {} has schema {}, this version reads schema {}",
				path::file(&run),
				number(u64::from(found)),
				number(u64::from(expected))
			),
			Self::Write(source) => prose!("cannot write output: {}", io_error(&source)),
		}
	}

	pub(crate) fn write(source: io::Error) -> Self {
		Self::Write(Arc::new(source))
	}
}

impl Display for RenderError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str(&plain_text(&self.prose()))
	}
}

impl Error for RenderError {}
