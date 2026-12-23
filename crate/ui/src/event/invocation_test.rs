use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt as _;
use std::path::Path;

use super::{EnvOverride, Invocation};

#[test]
fn invocation_shape() {
	let invocation = Invocation {
		argv: vec!["git".to_owned(), "commit".to_owned()],
		cwd: "~/dev/demo".to_owned(),
		env: vec![EnvOverride {
			name: "TOKEN".to_owned(),
			value: None,
		}],
		env_cleared: false,
		env_removed: Vec::new(),
	};
	assert_eq!(
		serde_json::to_string(&invocation).unwrap(),
		r#"{"argv":["git","commit"],"cwd":"~/dev/demo","env":[{"name":"TOKEN"}]}"#
	);
}

#[test]
fn invocation_shows_a_removed_env_name() {
	let invocation = Invocation {
		env_removed: vec!["GIT_DIR".to_owned()],
		..Invocation::from_os(&[OsString::from("api")], Path::new("/"), Vec::new())
	};
	let text = serde_json::to_string(&invocation).unwrap();
	assert_eq!(
		text,
		r#"{"argv":["api"],"cwd":"/","env":[],"env_removed":["GIT_DIR"]}"#
	);
	assert_eq!(
		serde_json::from_str::<Invocation>(&text).unwrap(),
		invocation
	);
}

#[test]
fn invocation_of_an_older_log_removed_no_env() {
	assert_eq!(
		serde_json::from_str::<Invocation>(r#"{"argv":["api"],"cwd":"/","env":[]}"#).unwrap(),
		Invocation::from_os(&[OsString::from("api")], Path::new("/"), Vec::new())
	);
}

#[test]
fn invocation_shows_a_cleared_env() {
	let invocation = Invocation {
		env_cleared: true,
		..Invocation::from_os(&[OsString::from("api")], Path::new("/"), Vec::new())
	};
	let text = serde_json::to_string(&invocation).unwrap();
	assert_eq!(
		text,
		r#"{"argv":["api"],"cwd":"/","env":[],"env_cleared":true}"#
	);
	assert_eq!(
		serde_json::from_str::<Invocation>(&text).unwrap(),
		invocation
	);
}

#[test]
fn invocation_keeps_a_plain_override_value() {
	let invocation = Invocation::from_os(
		&[],
		Path::new("/"),
		vec![EnvOverride {
			name: "A".to_owned(),
			value: Some("b".to_owned()),
		}],
	);
	assert_eq!(
		serde_json::to_string(&invocation).unwrap(),
		r#"{"argv":[],"cwd":"/","env":[{"name":"A","value":"b"}]}"#
	);
}

#[test]
fn invocation_argv_is_lossy_utf8() {
	let invocation = Invocation::from_os(
		&[OsString::from_vec(b"a\xffb".to_vec())],
		Path::new("/work"),
		Vec::new(),
	);
	assert_eq!(invocation.argv, ["a\u{fffd}b"]);
	assert_eq!(invocation.cwd, "/work");
}
