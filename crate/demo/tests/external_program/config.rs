use std::fs;
use std::path::PathBuf;

use crate::scratch::{APP_NAME, Scratch, text};

const DEFAULT_SHOW: &str =
	"[greeting]\nname = \"world\" # default\n\n[run]\nage = \"1d\" # default\n";

fn config_file(scratch: &Scratch) -> PathBuf {
	scratch
		.path()
		.join(".config")
		.join(APP_NAME)
		.join("config.toml")
}

#[test]
fn config_init_writes_a_template_that_shows_as_default() {
	let scratch = Scratch::new();
	let _init = scratch.demo().args(["config", "init"]).assert().success();
	assert_eq!(
		fs::read_to_string(config_file(&scratch)).unwrap(),
		"[greeting]\n# name = \"world\"\n\n[run]\n# age = \"1d\"\n"
	);
	let show = scratch.demo().args(["config", "show"]).assert().success();
	assert_eq!(text(&show.get_output().stdout), DEFAULT_SHOW);
}

#[test]
fn config_init_refuses_an_existing_file() {
	let scratch = Scratch::new();
	let _first = scratch.demo().args(["config", "init"]).assert().success();
	let second = scratch
		.demo()
		.args(["config", "init"])
		.assert()
		.code(73_i32);
	assert!(text(&second.get_output().stderr).contains("already exists"));
}

#[test]
fn broken_config_warns_and_the_run_goes_on() {
	let scratch = Scratch::new();
	let file = config_file(&scratch);
	fs::create_dir_all(file.parent().unwrap()).unwrap();
	fs::write(&file, "[run]\nage = = 1\n").unwrap();
	let assert = scratch.exec().args(["--", "true"]).assert().success();
	let err = text(&assert.get_output().stderr);
	assert!(err.starts_with("warning: "), "{err}");
	assert!(err.contains("line 2 is not valid toml"), "{err}");
}
