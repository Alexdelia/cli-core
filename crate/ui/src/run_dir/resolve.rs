use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::entry::dir_name_list;
use super::latest::LATEST;
use super::resolve_error::ResolveError;
use super::run_id::RunId;

pub fn resolve(root: &Path, selector: Option<&str>) -> Result<PathBuf, ResolveError> {
	selector
		.filter(|prefix| *prefix != LATEST)
		.map_or_else(|| latest(root), |prefix| by_prefix(root, prefix))
}

fn by_prefix(root: &Path, prefix: &str) -> Result<PathBuf, ResolveError> {
	let mut candidate_list: Vec<String> = dir_name_list(root)
		.map_err(|error| io_error_at(root, &error))?
		.into_iter()
		.filter_map(|name| name.into_string().ok())
		.filter(|name| name.starts_with(prefix) && name.parse::<RunId>().is_ok())
		.collect();
	candidate_list.sort();
	if candidate_list.iter().any(|name| name == prefix) {
		return Ok(root.join(prefix));
	}
	if candidate_list.len() > 1 {
		return Err(ResolveError::Ambiguous {
			candidate_list,
			prefix: prefix.to_owned(),
		});
	}
	candidate_list
		.first()
		.map(|only| root.join(only))
		.ok_or_else(|| ResolveError::NotFound {
			prefix: prefix.to_owned(),
			root: root.to_path_buf(),
		})
}

pub(super) fn io_error_at(root: &Path, error: &io::Error) -> ResolveError {
	if error.kind() == io::ErrorKind::NotFound {
		no_run(root)
	} else {
		ResolveError::Io {
			kind: error.kind(),
			root: root.to_path_buf(),
		}
	}
}

fn latest(root: &Path) -> Result<PathBuf, ResolveError> {
	match fs::read_link(root.join(LATEST)) {
		Ok(target) => Some(root.join(target))
			.filter(|run| run.is_dir())
			.ok_or_else(|| no_run(root)),
		Err(error) => Err(io_error_at(root, &error)),
	}
}

pub(super) fn no_run(root: &Path) -> ResolveError {
	ResolveError::NoRun {
		root: root.to_path_buf(),
	}
}
