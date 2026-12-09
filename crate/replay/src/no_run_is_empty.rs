use std::io;
use std::path::Path;

use ui::run_dir::{ResolveError, RunSummary};

pub(crate) fn no_run_is_empty(
	root: &Path,
	error: &io::Error,
) -> Result<Vec<RunSummary>, ResolveError> {
	if error.kind() == io::ErrorKind::NotFound {
		Ok(Vec::new())
	} else {
		Err(ResolveError::Io {
			kind: error.kind(),
			root: root.to_path_buf(),
		})
	}
}
