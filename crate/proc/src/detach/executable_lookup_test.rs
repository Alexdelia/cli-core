use std::ffi::OsString;
use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use super::executable_lookup::launcher_on;
use crate::runner::SpawnErrorKind;

#[test]
fn launcher_is_found_on_the_given_path() {
	let tmp = tempfile::tempdir().unwrap();
	let path = tmp.path().join("setsid");
	fs::write(&path, b"").unwrap();
	fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
	assert_eq!(launcher_on(tmp.path().as_os_str()).unwrap(), path);
}

#[test]
fn launcher_missing_from_the_given_path_is_its_own_kind() {
	let tmp = tempfile::tempdir().unwrap();
	let in_empty_directory = launcher_on(tmp.path().as_os_str()).unwrap_err();
	assert_eq!(in_empty_directory.kind, SpawnErrorKind::LauncherMissing);
	let on_empty_path = launcher_on(&OsString::new()).unwrap_err();
	assert_eq!(on_empty_path.kind, SpawnErrorKind::LauncherMissing);
}
