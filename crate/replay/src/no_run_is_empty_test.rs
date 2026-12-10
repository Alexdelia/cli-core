use std::io;
use std::path::Path;

use ui::run_dir::ResolveError;

use crate::no_run_is_empty::no_run_is_empty;

const ROOT: &str = "/srv/log";

#[test]
fn missing_root_is_an_empty_list() {
	let missing = io::Error::from(io::ErrorKind::NotFound);
	assert_eq!(no_run_is_empty(Path::new(ROOT), &missing), Ok(Vec::new()));
}

#[test]
fn other_error_names_the_root() {
	let denied = io::Error::from(io::ErrorKind::PermissionDenied);
	assert_eq!(
		no_run_is_empty(Path::new(ROOT), &denied),
		Err(ResolveError::Io {
			kind: io::ErrorKind::PermissionDenied,
			root: Path::new(ROOT).to_path_buf(),
		})
	);
}
