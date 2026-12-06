use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;

pub(super) fn dir_name_list(root: &Path) -> io::Result<Vec<OsString>> {
	Ok(fs::read_dir(root)?
		.filter_map(Result::ok)
		.filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
		.map(|entry| entry.file_name())
		.collect())
}
