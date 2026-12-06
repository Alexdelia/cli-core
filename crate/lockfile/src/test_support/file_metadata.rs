use std::fs;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;

pub(crate) fn inode(path: &Path) -> u64 {
	fs::metadata(path).unwrap().ino()
}

pub(crate) fn mode(path: &Path) -> u32 {
	fs::metadata(path).unwrap().permissions().mode() & 0o777
}
