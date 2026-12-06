use std::fs;
use std::io;
use std::process;

use super::latest::point_latest;

#[test]
fn point_latest_replaces_atomically() {
	let tmp = tempfile::tempdir().unwrap();
	let old = tmp.path().join("old");
	let new = tmp.path().join("new");
	fs::create_dir_all(&old).unwrap();
	fs::create_dir_all(&new).unwrap();
	point_latest(tmp.path(), &old).unwrap();
	assert_eq!(fs::read_link(tmp.path().join("latest")).unwrap(), old);
	point_latest(tmp.path(), &new).unwrap();
	assert_eq!(fs::read_link(tmp.path().join("latest")).unwrap(), new);
	assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 3);
}

#[test]
fn point_latest_survives_stale_staging_link() {
	let tmp = tempfile::tempdir().unwrap();
	let run = tmp.path().join("run");
	fs::create_dir_all(&run).unwrap();
	let staging = tmp.path().join(format!(".latest.{}", process::id()));
	fs::write(&staging, "").unwrap();
	point_latest(tmp.path(), &run).unwrap();
	assert_eq!(fs::read_link(tmp.path().join("latest")).unwrap(), run);
}

#[test]
fn point_latest_fails_when_root_is_missing() {
	let tmp = tempfile::tempdir().unwrap();
	let error = point_latest(&tmp.path().join("missing"), tmp.path()).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::NotFound);
}

#[test]
fn point_latest_fails_when_staging_cannot_be_removed() {
	let tmp = tempfile::tempdir().unwrap();
	let staging = tmp.path().join(format!(".latest.{}", process::id()));
	fs::create_dir_all(&staging).unwrap();
	fs::write(staging.join("occupant"), "").unwrap();
	let _refused = point_latest(tmp.path(), tmp.path()).unwrap_err();
}
