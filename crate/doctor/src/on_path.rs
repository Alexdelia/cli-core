use std::env::split_paths;
use std::ffi::OsStr;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

const EXECUTABLE_MASK: u32 = 0o111;

#[must_use]
pub fn is_on_path(path: &OsStr, name: &str) -> bool {
	found_on_path(path, name).is_some()
}

#[must_use]
pub fn found_on_path(path: &OsStr, name: &str) -> Option<PathBuf> {
	executable_on_path_list(path, name).next()
}

pub fn executable_on_path_list<'path>(
	path: &'path OsStr,
	name: &'path str,
) -> impl Iterator<Item = PathBuf> + 'path {
	split_paths(path)
		.filter(|directory| directory.is_absolute())
		.map(move |directory| directory.join(name))
		.filter(|candidate| is_executable_file(candidate))
}

fn is_executable_file(candidate: &Path) -> bool {
	candidate.metadata().is_ok_and(|metadata| {
		metadata.is_file() && metadata.permissions().mode() & EXECUTABLE_MASK != 0
	})
}
