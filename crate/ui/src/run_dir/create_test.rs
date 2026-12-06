use std::fs;
use std::io;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::Path;

use rustix::process::getuid;

use super::create::{create, create_owned_by};
use super::create_error::CreateError;
use super::run_id::RunId;
use crate::label;
use crate::test_support::private_root::private_root;
use crate::test_support::zone::zoned;

fn doctor() -> RunId {
	RunId::new(zoned(12), label!("doctor"), 4242)
}

fn assert_refused(error: &CreateError, dir: &Path, kind: io::ErrorKind) {
	assert_eq!(error.dir, dir, "{error:?}");
	assert_eq!(error.source.kind(), kind, "{error:?}");
}

#[test]
fn create_makes_private_run_dir() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("demo-1").join("log");
	let (id, run) = create(&root, doctor()).unwrap();
	assert_eq!(run, root.join("2026-10-23T15:30:12+02:00_doctor_4242"));
	assert_eq!(id, doctor());
	assert!(run.is_dir());
}

#[test]
fn create_root_mode_0700() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("demo-1").join("log");
	let (_, run) = create(&root, doctor()).unwrap();
	let mode_list = [&root, root.parent().unwrap(), &run]
		.map(|dir| fs::metadata(dir).unwrap().permissions().mode() & 0o777);
	assert_eq!(mode_list, [0o700; 3]);
}

#[test]
fn create_collision_bumps_suffix() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap().join("log");
	let (_, first) = create(&root, doctor()).unwrap();
	let (id, second) = create(&root, doctor()).unwrap();
	let (_, third) = create(&root, doctor()).unwrap();
	assert_eq!(first, root.join("2026-10-23T15:30:12+02:00_doctor_4242"));
	assert_eq!(second, root.join("2026-10-23T15:30:12+02:00_doctor_4242-2"));
	assert_eq!(third, root.join("2026-10-23T15:30:12+02:00_doctor_4242-3"));
	assert_eq!(id.to_string(), "2026-10-23T15:30:12+02:00_doctor_4242-2");
}

#[test]
fn create_fails_when_root_is_a_file() {
	let tmp = tempfile::tempdir().unwrap();
	let blocker = private_root(&tmp).unwrap();
	fs::remove_dir(&blocker).unwrap();
	fs::write(&blocker, "").unwrap();
	let error = create(&blocker, doctor()).unwrap_err();
	assert_refused(&error, &blocker, io::ErrorKind::PermissionDenied);
}

#[test]
fn create_fails_when_root_is_read_only() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap().join("log");
	fs::create_dir_all(&root).unwrap();
	fs::set_permissions(&root, fs::Permissions::from_mode(0o500)).unwrap();
	let result = create(&root, doctor());
	fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
	assert_refused(&result.unwrap_err(), &root, io::ErrorKind::PermissionDenied);
}

#[test]
fn create_refuses_a_root_owned_by_another_user() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("log");
	let foreign_uid = getuid().as_raw().wrapping_add(1);
	let error = create_owned_by(&root, doctor(), foreign_uid).unwrap_err();
	assert_refused(&error, tmp.path(), io::ErrorKind::PermissionDenied);
}

#[test]
fn symlinked_app_root_creates_nothing_in_target() {
	let tmp = tempfile::tempdir().unwrap();
	let target = tmp.path().join("target");
	fs::create_dir_all(&target).unwrap();
	let app = tmp.path().join("demo-1");
	symlink(&target, &app).unwrap();
	let error = create(&app.join("log"), doctor()).unwrap_err();
	assert_refused(&error, &app, io::ErrorKind::PermissionDenied);
	assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
}

#[test]
fn missing_tmpdir_is_not_created() {
	let tmp = tempfile::tempdir().unwrap();
	let missing = tmp.path().join("missing");
	let root = missing.join("demo-1").join("log");
	let error = create(&root, doctor()).unwrap_err();
	assert_refused(&error, &missing.join("demo-1"), io::ErrorKind::NotFound);
	assert!(!missing.exists());
}

#[test]
fn create_checks_only_the_root_and_its_parent() {
	let tmp = tempfile::tempdir().unwrap();
	fs::set_permissions(tmp.path(), fs::Permissions::from_mode(0o755)).unwrap();
	let app = tmp.path().join("demo-1");
	let _created = create(&app.join("log"), doctor()).unwrap();
	let error = create(&app, doctor()).unwrap_err();
	assert_refused(&error, tmp.path(), io::ErrorKind::PermissionDenied);
	let _refused = create(Path::new("/"), doctor()).unwrap_err();
}
