use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use app::Exit;
use tempfile::TempDir;
use ui::{label, prose};

use crate::test_support::doctor_run::doctored;
use crate::{Executable, Probe as _, Status};

fn git() -> Executable {
	Executable {
		name: label!("git"),
		help: prose!("install git with the distro package manager"),
	}
}

fn dir_with_git(mode: u32) -> TempDir {
	let dir = TempDir::new().unwrap();
	let git = dir.path().join("git");
	fs::write(&git, "").unwrap();
	fs::set_permissions(&git, fs::Permissions::from_mode(mode)).unwrap();
	dir
}

fn missing() -> Status {
	Status::Missing {
		prose: prose!("not on PATH"),
		help: prose!("install git with the distro package manager"),
	}
}

#[test]
fn finds_executable_in_path() {
	let dir = dir_with_git(0o755);
	assert_eq!(git().located(dir.path().as_os_str()), Status::Ok);
}

#[test]
fn ignores_non_executable_file() {
	let dir = dir_with_git(0o644);
	assert_eq!(git().located(dir.path().as_os_str()), missing());
}

#[test]
fn ignores_directory_named_like_tool() {
	let dir = TempDir::new().unwrap();
	fs::create_dir_all(dir.path().join("git")).unwrap();
	assert_eq!(git().located(dir.path().as_os_str()), missing());
}

#[test]
fn tolerates_empty_relative_and_missing_path_entry() {
	let dir = dir_with_git(0o755);
	let mut path = OsString::from(":rel:/nonexistent:");
	path.push(dir.path());
	assert_eq!(git().located(&path), Status::Ok);
}

#[test]
fn symlink_to_executable_is_found() {
	let target_dir = dir_with_git(0o755);
	let dir = TempDir::new().unwrap();
	symlink(target_dir.path().join("git"), dir.path().join("git")).unwrap();
	assert_eq!(git().located(dir.path().as_os_str()), Status::Ok);
}

#[test]
fn broken_symlink_is_missing() {
	let dir = TempDir::new().unwrap();
	symlink(dir.path().join("gone"), dir.path().join("git")).unwrap();
	assert_eq!(git().located(dir.path().as_os_str()), missing());
}

#[test]
fn executable_is_labeled_by_its_name_without_command() {
	assert_eq!(git().label(), label!("git"));
	assert_eq!(git().command(), None);
}

#[test]
fn missing_executable_shows_the_app_help() {
	let probe = git();
	let (exit, text) = doctored(&[&probe]);
	assert_eq!(exit, Exit::Unavailable);
	let line_list: Vec<&str> = text.lines().take(3).collect();
	assert_eq!(
		line_list,
		[
			"{outcome}KO{/} {label}git{/} {duration}0ms{/}",
			"{keyword}error{/}: not on PATH",
			"{keyword}help{/}: install git with the distro package manager",
		]
	);
}
