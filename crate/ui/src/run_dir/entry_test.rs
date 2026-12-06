use std::fs;
use std::os::unix::fs::symlink;

use super::entry::dir_name_list;

#[test]
fn dir_name_list_keeps_real_dir_only() {
	let tmp = tempfile::tempdir().unwrap();
	fs::create_dir_all(tmp.path().join("run")).unwrap();
	fs::write(tmp.path().join("file"), "").unwrap();
	symlink(tmp.path().join("run"), tmp.path().join("link")).unwrap();
	assert_eq!(dir_name_list(tmp.path()).unwrap(), ["run"]);
}

#[test]
fn dir_name_list_fails_when_root_is_missing() {
	let tmp = tempfile::tempdir().unwrap();
	let _refused = dir_name_list(&tmp.path().join("missing")).unwrap_err();
}
