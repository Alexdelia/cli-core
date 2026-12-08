use std::io;
use std::path::PathBuf;

use app::Exit;
use ui::resource::{io_error, path};
use ui::{Notice, prose};

use crate::{ConfigError, InitError, warning};

fn file() -> PathBuf {
	PathBuf::from("/c/demo/config.toml")
}

#[test]
fn existing_file_helps_to_remove_it() {
	assert_eq!(
		InitError::Exists { file: file() }.notice(),
		Notice {
			help: Some(prose!("remove it to write a new template")),
			prose: prose!("{} already exists", path::file(&file())),
		}
	);
}

#[test]
fn no_location_reads_like_the_config_error() {
	assert_eq!(
		InitError::NoLocation.notice(),
		warning(&ConfigError::NoLocation)
	);
}

#[test]
fn create_and_write_name_their_path_and_io_error() {
	let kind = io::ErrorKind::PermissionDenied;
	let dir = PathBuf::from("/c/demo");
	assert_eq!(
		InitError::Create {
			dir: dir.clone(),
			kind
		}
		.notice(),
		Notice::from(prose!(
			"cannot create {}: {}",
			path::file(&dir),
			io_error(&io::Error::from(kind))
		))
	);
	assert_eq!(
		InitError::Write { file: file(), kind }.notice(),
		Notice::from(prose!(
			"cannot write {}: {}",
			path::file(&file()),
			io_error(&io::Error::from(kind))
		))
	);
}

#[test]
fn opening_an_existing_file_is_exists() {
	assert_eq!(
		InitError::opening(file(), &io::Error::from(io::ErrorKind::AlreadyExists)),
		InitError::Exists { file: file() }
	);
	assert_eq!(
		InitError::opening(file(), &io::Error::from(io::ErrorKind::StorageFull)),
		InitError::Write {
			file: file(),
			kind: io::ErrorKind::StorageFull
		}
	);
}

#[test]
fn each_error_has_its_exit() {
	let kind = io::ErrorKind::PermissionDenied;
	assert_eq!(Exit::from(&InitError::NoLocation), Exit::Config);
	assert_eq!(
		Exit::from(&InitError::Create { dir: file(), kind }),
		Exit::CantCreate
	);
	assert_eq!(
		Exit::from(&InitError::Exists { file: file() }),
		Exit::CantCreate
	);
	assert_eq!(
		Exit::from(&InitError::Write { file: file(), kind }),
		Exit::IoError
	);
}
