use std::fs;
use std::os::unix::fs::symlink;

use super::run_id::RunId;
use super::run_name_list::run_name_list;
use crate::label;
use crate::test_support::zone::zoned_at;

fn run_name(day: i8, second: i8, pid: u32) -> String {
	RunId::new(zoned_at(day, second), label!("doctor"), pid).to_string()
}

#[test]
fn run_name_list_is_newest_first() {
	let tmp = tempfile::tempdir().unwrap();
	let name_list = [run_name(21, 0, 1), run_name(23, 0, 2), run_name(22, 0, 3)];
	for name in &name_list {
		fs::create_dir_all(tmp.path().join(name)).unwrap();
	}
	symlink(tmp.path().join(&name_list[1]), tmp.path().join("latest")).unwrap();
	fs::write(tmp.path().join("notes.txt"), "").unwrap();
	fs::create_dir_all(tmp.path().join("2026-foreign")).unwrap();
	assert_eq!(
		run_name_list(tmp.path()).unwrap(),
		[1, 2, 0].map(|index| name_list[index].clone())
	);
}

#[test]
fn run_name_list_orders_by_instant_then_name() {
	let tmp = tempfile::tempdir().unwrap();
	let mut bumped = RunId::new(zoned_at(22, 0), label!("doctor"), 7);
	bumped.bump();
	let name_list = [run_name(22, 0, 7), bumped.to_string(), run_name(22, 1, 1)];
	for name in &name_list {
		fs::create_dir_all(tmp.path().join(name)).unwrap();
	}
	assert_eq!(
		run_name_list(tmp.path()).unwrap(),
		[2, 1, 0].map(|index| name_list[index].clone())
	);
}

#[test]
fn run_name_list_of_missing_root_is_error() {
	let missing = tempfile::tempdir().unwrap().path().join("missing");
	let _refused = run_name_list(&missing).unwrap_err();
	assert!(!missing.exists());
}
