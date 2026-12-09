use std::env::join_paths;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;

use tempfile::TempDir;

use crate::{executable_on_path_list, found_on_path, is_on_path};

fn dir_with_tool() -> TempDir {
	let dir = TempDir::new().unwrap();
	let tool = dir.path().join("tool");
	fs::write(&tool, "").unwrap();
	fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).unwrap();
	dir
}

fn joined(dir_list: &[&TempDir]) -> OsString {
	join_paths(dir_list.iter().map(|dir| dir.path())).unwrap()
}

#[test]
fn every_match_is_listed_in_path_order() {
	let first = dir_with_tool();
	let second = dir_with_tool();
	let path = joined(&[&first, &second]);
	let match_list: Vec<PathBuf> = executable_on_path_list(&path, "tool").collect();
	assert_eq!(
		match_list,
		[first.path().join("tool"), second.path().join("tool")]
	);
}

#[test]
fn found_is_the_first_match() {
	let first = dir_with_tool();
	let second = dir_with_tool();
	let path = joined(&[&first, &second]);
	assert_eq!(
		found_on_path(&path, "tool"),
		Some(first.path().join("tool"))
	);
	assert!(is_on_path(&path, "tool"));
}

#[test]
fn absent_tool_is_not_found() {
	let dir = dir_with_tool();
	let path = joined(&[&dir]);
	assert_eq!(found_on_path(&path, "other"), None);
	assert!(!is_on_path(&path, "other"));
}
