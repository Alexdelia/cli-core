use std::path::Path;

use super::root::log_root;

#[test]
fn log_root_defaults_to_tmp() {
	assert_eq!(
		log_root("demo", None, 1000),
		Path::new("/tmp/demo-1000/log")
	);
}

#[test]
fn log_root_empty_tmpdir_falls_back_to_tmp() {
	assert_eq!(
		log_root("demo", Some(Path::new("")), 1000),
		Path::new("/tmp/demo-1000/log")
	);
}

#[test]
fn log_root_follows_tmpdir() {
	assert_eq!(
		log_root("demo", Some(Path::new("/run/user/1000")), 1000),
		Path::new("/run/user/1000/demo-1000/log")
	);
}

#[test]
fn log_root_uses_the_app_name() {
	assert_eq!(
		log_root("other-app", None, 42),
		Path::new("/tmp/other-app-42/log")
	);
}
