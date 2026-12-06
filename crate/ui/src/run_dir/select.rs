use std::path::{Path, PathBuf};

use super::resolve::io_error_at;
use super::resolve_error::ResolveError;
use super::run_filter::RunFilter;
use super::run_name_list::run_id_list;
use super::run_scope_name::RunScopeName;

pub fn select(
	root: &Path,
	filter: &RunFilter,
	scope_name: RunScopeName,
) -> Result<PathBuf, ResolveError> {
	run_id_list(root)
		.map_err(|error| io_error_at(root, &error))?
		.into_iter()
		.filter(|id| filter.accepts_process(id))
		.map(|id| root.join(id.to_string()))
		.find(|run_dir| filter.scope.accepts_run(run_dir))
		.ok_or_else(|| ResolveError::NoMatch {
			process: filter.process.clone(),
			root: root.to_path_buf(),
			scope: filter.scope.clone(),
			scope_name,
		})
}
