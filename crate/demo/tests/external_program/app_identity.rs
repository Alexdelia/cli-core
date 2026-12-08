use std::fs;

use ui::Event;

use crate::scratch::{APP_NAME, Scratch, text};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn run_log_lives_under_the_app_name() {
	let scratch = Scratch::new();
	let _assert = scratch.exec().args(["--", "echo", "hi"]).assert().success();
	let root_name_list: Vec<String> = fs::read_dir(scratch.path())
		.unwrap()
		.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
		.collect();
	let expected = scratch.app_root();
	assert_eq!(
		root_name_list,
		[expected.file_name().unwrap().to_string_lossy()]
	);
	assert!(root_name_list[0].starts_with(&format!("{APP_NAME}-")));
	assert!(scratch.latest_event_file().is_file());
	assert!(scratch.latest_run_log().is_file());
}

#[test]
fn header_version_is_the_app_version() {
	let scratch = Scratch::new();
	let _assert = scratch.exec().args(["--", "echo", "hi"]).assert().success();
	let header = scratch
		.event_list()
		.into_iter()
		.find_map(|event| {
			if let Event::RunStarted(header) = event {
				Some(header)
			} else {
				None
			}
		})
		.unwrap();
	assert_eq!(header.version, APP_VERSION);
}

#[test]
fn invalid_log_variable_names_the_app_variable() {
	let scratch = Scratch::new();
	let assert = scratch
		.exec()
		.env("DEMO_LOG", "no=such=filter")
		.args(["--", "echo", "hi"])
		.assert()
		.success();
	let output = assert.get_output();
	let shown = format!("{}{}", text(&output.stdout), text(&output.stderr));
	assert!(shown.contains("DEMO_LOG"), "{shown}");
}
