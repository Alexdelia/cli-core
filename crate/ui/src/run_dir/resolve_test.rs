use std::fs;
use std::io;
use std::os::unix::fs::symlink;

use super::create::create;
use super::latest::point_latest;
use super::resolve::{no_run, resolve};
use super::resolve_error::ResolveError;
use super::run_id::RunId;
use crate::label;
use crate::test_support::private_root::private_root;
use crate::test_support::zone::zoned_at;

fn run_id(day: i8, pid: u32) -> RunId {
	RunId::new(zoned_at(day, 0), label!("doctor"), pid)
}

#[test]
fn resolve_latest() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (_, first) = create(&root, run_id(21, 1)).unwrap();
	let (_, second) = create(&root, run_id(22, 1)).unwrap();
	point_latest(&root, &first).unwrap();
	point_latest(&root, &second).unwrap();
	assert_eq!(resolve(&root, None), Ok(second));
}

#[test]
fn resolve_latest_word_follows_the_link() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (_, first) = create(&root, run_id(21, 1)).unwrap();
	let _sibling_1 = create(&root, run_id(22, 1)).unwrap();
	point_latest(&root, &first).unwrap();
	assert_eq!(resolve(&root, Some("latest")), Ok(first));
}

#[test]
fn resolve_unique_prefix() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _sibling_2 = create(&root, run_id(21, 1)).unwrap();
	let (_, second) = create(&root, run_id(22, 1)).unwrap();
	assert_eq!(resolve(&root, Some("2026-10-22")), Ok(second));
}

#[test]
fn resolve_ambiguous_lists_candidate() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _sibling_3 = create(&root, run_id(22, 7)).unwrap();
	let _sibling_4 = create(&root, run_id(22, 8)).unwrap();
	assert_eq!(
		resolve(&root, Some("2026-10-22")),
		Err(ResolveError::Ambiguous {
			candidate_list: vec![
				"2026-10-22T15:30:00+02:00_doctor_7".to_owned(),
				"2026-10-22T15:30:00+02:00_doctor_8".to_owned(),
			],
			prefix: "2026-10-22".to_owned(),
		})
	);
}

#[test]
fn resolve_exact_name_beats_longer_sibling() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (_, exact) = create(&root, run_id(22, 7)).unwrap();
	let _sibling_5 = create(&root, run_id(22, 7)).unwrap();
	let name = exact.file_name().unwrap().to_str().unwrap();
	assert_eq!(resolve(&root, Some(name)), Ok(exact.clone()));
}

#[test]
fn resolve_no_run() {
	let tmp = tempfile::tempdir().unwrap();
	assert_eq!(resolve(tmp.path(), None), Err(no_run(tmp.path())));
}

#[test]
fn resolve_latest_dangling_is_no_run() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (_, run) = create(&root, run_id(22, 1)).unwrap();
	point_latest(&root, &run).unwrap();
	fs::remove_dir(&run).unwrap();
	assert_eq!(resolve(&root, None), Err(no_run(&root)));
}

#[test]
fn resolve_not_found() {
	let tmp = tempfile::tempdir().unwrap();
	fs::create_dir_all(tmp.path().join("2026-10-22-foreign")).unwrap();
	assert_eq!(
		resolve(tmp.path(), Some("2026")),
		Err(ResolveError::NotFound {
			prefix: "2026".to_owned(),
			root: tmp.path().to_path_buf(),
		})
	);
}

#[test]
fn resolve_missing_root_is_no_run() {
	let missing = tempfile::tempdir().unwrap().path().join("missing");
	assert_eq!(resolve(&missing, None), Err(no_run(&missing)));
	assert_eq!(resolve(&missing, Some("2026")), Err(no_run(&missing)));
}

#[test]
fn resolve_unreadable_root_is_io_error() {
	let tmp = tempfile::tempdir().unwrap();
	let blocker = tmp.path().join("blocker");
	fs::write(&blocker, "").unwrap();
	let expected = Err(ResolveError::Io {
		kind: io::ErrorKind::NotADirectory,
		root: blocker.clone(),
	});
	assert_eq!(resolve(&blocker, None), expected);
	assert_eq!(resolve(&blocker, Some("2026")), expected);
}

#[test]
fn resolve_latest_relative_target_is_joined_to_root() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (_, run) = create(&root, run_id(22, 1)).unwrap();
	let name = run.file_name().unwrap();
	symlink(name, root.join("latest")).unwrap();
	assert_eq!(resolve(&root, None), Ok(run));
}
