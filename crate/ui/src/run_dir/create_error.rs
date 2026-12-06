use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::io;
use std::path::{Path, PathBuf};

use crate::prose;
use crate::prose::Prose;
use crate::resource::{io_error, path};
use crate::serializer::plain_text;

#[derive(Debug)]
pub struct CreateError {
	pub dir: PathBuf,
	pub source: io::Error,
}

impl CreateError {
	pub(crate) fn creating(dir: &Path) -> impl FnOnce(io::Error) -> Self {
		let failed_dir = dir.to_path_buf();
		move |source| Self {
			dir: failed_dir,
			source,
		}
	}

	#[must_use]
	pub fn prose(&self) -> Prose {
		prose!(
			"cannot create run log in {}: {}",
			path::file(&self.dir),
			io_error(&self.source)
		)
	}
}

impl Display for CreateError {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.write_str(&plain_text(&self.prose()))
	}
}

impl Error for CreateError {}
