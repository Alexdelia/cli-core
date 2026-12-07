use std::io;
use std::path::PathBuf;

use ui::test_support::captured::captured;
use ui::{OutputOption, THEME};

use super::fail_without_cwd;
use crate::test_support::demo_app::DEMO;
use crate::{Environment, Exit};

#[test]
fn missing_cwd_is_an_os_error() {
	let env = Environment::from_lookup(DEMO, &|_| None, 1000, Ok(PathBuf::from("/")));
	let error = io::Error::from(io::ErrorKind::NotFound);
	let mut live = captured(None);
	let exit = fail_without_cwd(
		&mut live.stdio,
		&env,
		OutputOption::default(),
		&THEME,
		&error,
	);
	assert_eq!(exit, Exit::OsError);
	let text = live.err.text().unwrap_or_default();
	assert!(
		text.starts_with("error: cannot read the current directory: "),
		"{text:?}"
	);
	assert!(text.contains(&error.to_string()), "{text:?}");
}
