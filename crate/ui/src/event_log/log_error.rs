use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::sync::Arc;

use crate::prose;
use crate::prose::Prose;
use crate::resource::io_error;
use crate::run_dir::CreateError;
use crate::serializer::plain_text;

#[derive(Clone, Debug)]
pub enum LogError {
	Append(Arc<io::Error>),
	Create(Arc<CreateError>),
	Sink(Arc<io::Error>),
}

impl LogError {
	pub(crate) fn append(source: io::Error) -> Self {
		Self::Append(Arc::new(source))
	}

	#[must_use]
	pub fn is_broken_pipe(&self) -> bool {
		matches!(self.clone(), Self::Sink(source) if source.kind() == io::ErrorKind::BrokenPipe)
	}

	#[must_use]
	pub fn prose(&self) -> Prose {
		match self.clone() {
			Self::Append(source) => {
				prose!("cannot append to the event log: {}", io_error(&source))
			}
			Self::Create(create) => create.prose(),
			Self::Sink(source) => prose!("cannot write output: {}", io_error(&source)),
		}
	}

	pub(crate) fn sink(source: io::Error) -> Self {
		Self::Sink(Arc::new(source))
	}
}

impl Display for LogError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str(&plain_text(&self.prose()))
	}
}

impl Error for LogError {}

impl From<CreateError> for LogError {
	fn from(create: CreateError) -> Self {
		Self::Create(Arc::new(create))
	}
}
