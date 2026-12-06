use std::ffi::OsString;
use std::fs::{self, File};
use std::os::unix::ffi::OsStringExt as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;

use super::run_id::RunId;
use super::sweep::{DEFAULT_RETENTION, expired, sweep};
use crate::label;
use crate::test_support::zone::zoned_at;

fn run_name(day: i8) -> String {
	RunId::new(zoned_at(day, 0), label!("doctor"), 1).to_string()
}

fn now() -> Timestamp {
	zoned_at(23, 0).timestamp()
}

#[test]
fn default_retention_is_a_seven_day_age() {
	assert_eq!(DEFAULT_RETENTION.as_secs(), 604_800);
}

#[test]
fn expired_selects_older_than_keep() {
	let entry_list: Vec<OsString> = [15, 22, 16].map(|day| run_name(day).into()).into();
	assert_eq!(
		expired(
			Path::new("/nonexistent"),
			&entry_list,
			now(),
			DEFAULT_RETENTION,
			Path::new("")
		),
		[OsString::from(run_name(15))]
	);
}

#[test]
fn expired_ignores_unparsable_and_non_utf8_name() {
	let entry_list = vec![
		OsString::from("latest"),
		OsString::from("2026-foo"),
		OsString::from_vec(vec![0xff]),
	];
	assert_eq!(
		expired(
			Path::new("/nonexistent"),
			&entry_list,
			now(),
			Duration::ZERO,
			Path::new("")
		),
		Vec::<OsString>::new()
	);
}

#[test]
fn expired_is_empty_when_cutoff_overflows() {
	let entry_list = vec![OsString::from(run_name(1))];
	assert_eq!(
		expired(
			Path::new("/nonexistent"),
			&entry_list,
			now(),
			Duration::MAX,
			Path::new("")
		),
		Vec::<OsString>::new()
	);
}

#[test]
fn sweep_deletes_expired_run_only() {
	let tmp = tempfile::tempdir().unwrap();
	let old = tmp.path().join(run_name(15));
	let recent = tmp.path().join(run_name(22));
	fs::create_dir_all(old.join("nested")).unwrap();
	File::create(old.join("events.jsonl"))
		.unwrap()
		.set_modified(zoned_at(15, 0).timestamp().try_into().unwrap())
		.unwrap();
	fs::create_dir_all(&recent).unwrap();
	assert_eq!(
		sweep(tmp.path(), now(), DEFAULT_RETENTION, Path::new("")).unwrap(),
		1
	);
	assert!(!old.exists());
	assert!(recent.is_dir());
}

#[test]
fn sweep_ignores_foreign_entry() {
	let tmp = tempfile::tempdir().unwrap();
	let foreign_dir_list = ["latest", "2026-foo"].map(|name| tmp.path().join(name));
	for dir in &foreign_dir_list {
		fs::create_dir_all(dir).unwrap();
	}
	let note_file = tmp.path().join("notes.txt");
	let run_like_file = tmp.path().join(run_name(1));
	fs::write(&note_file, "").unwrap();
	fs::write(&run_like_file, "").unwrap();
	assert_eq!(
		sweep(tmp.path(), now(), DEFAULT_RETENTION, Path::new("")).unwrap(),
		0
	);
	assert!(foreign_dir_list.iter().all(|dir| dir.is_dir()));
	assert!(note_file.is_file());
	assert!(run_like_file.is_file());
}

#[test]
fn sweep_fails_when_root_is_missing() {
	let tmp = tempfile::tempdir().unwrap();
	let _refused = sweep(
		&tmp.path().join("missing"),
		now(),
		DEFAULT_RETENTION,
		Path::new(""),
	)
	.unwrap_err();
}

#[test]
fn sweep_removes_later_dir_after_a_failure() {
	let tmp = tempfile::tempdir().unwrap();
	let stuck = tmp.path().join(run_name(1)).join("sub");
	let later = tmp.path().join(run_name(2));
	fs::create_dir_all(&stuck).unwrap();
	fs::write(stuck.join("file"), "").unwrap();
	fs::create_dir_all(&later).unwrap();
	fs::set_permissions(&stuck, fs::Permissions::from_mode(0o500)).unwrap();
	let result = sweep(tmp.path(), now(), DEFAULT_RETENTION, Path::new(""));
	fs::set_permissions(&stuck, fs::Permissions::from_mode(0o700)).unwrap();
	let _refused = result.unwrap_err();
	assert!(!later.exists());
}

#[test]
fn sweep_fails_when_removal_is_refused() {
	let tmp = tempfile::tempdir().unwrap();
	let old = tmp.path().join(run_name(1));
	fs::create_dir_all(&old).unwrap();
	fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o500)).unwrap();
	let result = sweep(tmp.path(), now(), DEFAULT_RETENTION, Path::new(""));
	fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o700)).unwrap();
	let _refused = result.unwrap_err();
}

#[test]
fn sweep_keeps_the_current_run_even_without_retention() {
	let tmp = tempfile::tempdir().unwrap();
	let current = tmp.path().join(run_name(1));
	let other = tmp.path().join(run_name(2));
	fs::create_dir_all(&current).unwrap();
	fs::create_dir_all(&other).unwrap();
	assert_eq!(
		sweep(tmp.path(), now(), Duration::ZERO, &current).unwrap(),
		1
	);
	assert!(current.is_dir());
	assert!(!other.exists());
}

#[test]
fn sweep_keeps_an_aged_run_still_holding_its_lock() {
	let tmp = tempfile::tempdir().unwrap();
	let live = tmp.path().join(run_name(1));
	let dead = tmp.path().join(run_name(2));
	let unknown = tmp.path().join(run_name(3));
	for dir in [&live, &dead, &unknown] {
		fs::create_dir_all(dir).unwrap();
	}
	let holder = File::create(live.join("run.lock")).unwrap();
	holder.try_lock().unwrap();
	let _dead_lock = File::create(dead.join("run.lock")).unwrap();
	symlink(live.join("run.lock"), unknown.join("run.lock")).unwrap();
	assert_eq!(
		sweep(tmp.path(), now(), DEFAULT_RETENTION, Path::new("")).unwrap(),
		1
	);
	assert!(live.is_dir());
	assert!(!dead.exists());
	assert!(unknown.is_dir());
}

#[test]
fn run_with_an_old_stamp_but_a_fresh_event_file_is_kept() {
	let tmp = tempfile::tempdir().unwrap();
	let live = tmp.path().join(run_name(1));
	fs::create_dir_all(&live).unwrap();
	File::create(live.join("events.jsonl"))
		.unwrap()
		.set_modified(now().try_into().unwrap())
		.unwrap();
	assert_eq!(
		sweep(tmp.path(), now(), DEFAULT_RETENTION, Path::new("")).unwrap(),
		0
	);
	assert!(live.is_dir());
}
