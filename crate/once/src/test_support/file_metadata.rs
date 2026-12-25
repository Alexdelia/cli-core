use std::fs::{self, File, Permissions};
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::Path;
use std::time::{Duration, SystemTime};

use jiff::Timestamp;

pub(crate) fn inode(path: &Path) -> u64 {
	fs::metadata(path).unwrap().ino()
}

pub(crate) fn mode(path: &Path) -> u32 {
	fs::metadata(path).unwrap().permissions().mode() & 0o777
}

pub(crate) fn modified(path: &Path) -> Timestamp {
	let system_time = fs::metadata(path).unwrap().modified().unwrap();
	Timestamp::try_from(system_time).unwrap()
}

pub(crate) fn set_age(path: &Path, now: Timestamp, age: Duration) {
	let modified = SystemTime::try_from(now).unwrap().checked_sub(age).unwrap();
	File::open(path).unwrap().set_modified(modified).unwrap();
}

pub(crate) fn set_mode(path: &Path, mode: u32) {
	fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}
