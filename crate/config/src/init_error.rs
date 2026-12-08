use std::io;
use std::path::PathBuf;

use app::Exit;
use ui::resource::{io_error, path};
use ui::{Notice, prose};

use crate::{ConfigError, warning};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InitError {
	Create { dir: PathBuf, kind: io::ErrorKind },
	Exists { file: PathBuf },
	NoLocation,
	Write { file: PathBuf, kind: io::ErrorKind },
}

impl InitError {
	#[must_use]
	pub fn notice(&self) -> Notice {
		match self.clone() {
			Self::Create { dir, kind } => Notice::from(prose!(
				"cannot create {}: {}",
				path::file(&dir),
				io_error(&io::Error::from(kind))
			)),
			Self::Exists { file } => Notice {
				help: Some(prose!("remove it to write a new template")),
				prose: prose!("{} already exists", path::file(&file)),
			},
			Self::NoLocation => warning(&ConfigError::NoLocation),
			Self::Write { file, kind } => Notice::from(prose!(
				"cannot write {}: {}",
				path::file(&file),
				io_error(&io::Error::from(kind))
			)),
		}
	}

	#[must_use]
	pub fn opening(file: PathBuf, error: &io::Error) -> Self {
		if error.kind() == io::ErrorKind::AlreadyExists {
			Self::Exists { file }
		} else {
			Self::Write {
				file,
				kind: error.kind(),
			}
		}
	}
}

impl From<&InitError> for Exit {
	fn from(error: &InitError) -> Self {
		match error.clone() {
			InitError::Create {
				dir: _dir,
				kind: _kind,
			} => Self::CantCreate,
			InitError::Exists { file: _file } => Self::CantCreate,
			InitError::NoLocation => Self::Config,
			InitError::Write {
				file: _file,
				kind: _kind,
			} => Self::IoError,
		}
	}
}
