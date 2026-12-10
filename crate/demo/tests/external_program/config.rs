use std::fs;
use std::path::PathBuf;

use crate::exit_code::{CANT_CREATE_EXIT, CONFIG_EXIT, PASSED_EXIT};
use crate::scratch::{APP_NAME, Scratch, text};

const DEFAULT_SHOW: &str =
	"[greeting]\nname = \"world\" # default\n\n[run]\nage = \"1d\" # default\n";
const WRONG_TYPE_AGE: &str = "[run]\nage = 3\n";

fn config_file(scratch: &Scratch) -> PathBuf {
	scratch
		.path()
		.join(".config")
		.join(APP_NAME)
		.join("config.toml")
}

fn written_config(scratch: &Scratch, content: &str) {
	let file = config_file(scratch);
	fs::create_dir_all(file.parent().unwrap()).unwrap();
	fs::write(&file, content).unwrap();
}

fn bad_config_show(content: &str) -> String {
	let scratch = Scratch::new();
	written_config(&scratch, content);
	let assert = scratch
		.demo()
		.args(["config", "show"])
		.assert()
		.code(CONFIG_EXIT)
		.stdout("");
	text(&assert.get_output().stderr)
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
	let file = config_file(&scratch);
	let template = fs::read_to_string(&file).unwrap();
	let second = scratch
		.demo()
		.args(["config", "init"])
		.assert()
		.code(CANT_CREATE_EXIT);
	let stderr = text(&second.get_output().stderr);
	assert!(stderr.contains("already exists"), "{stderr}");
	assert!(stderr.contains(&*file.to_string_lossy()), "{stderr}");
	assert_eq!(fs::read_to_string(&file).unwrap(), template);
}

#[test]
fn config_show_marks_origin() {
	let scratch = Scratch::new();
	let xdg = scratch.path().join("xdg");
	let dir = xdg.join(APP_NAME);
	fs::create_dir_all(&dir).unwrap();
	fs::write(dir.join("config.toml"), "[greeting]\nname = \"you\"\n").unwrap();
	let assert = scratch
		.demo()
		.env("XDG_CONFIG_HOME", &xdg)
		.args(["config", "show"])
		.assert()
		.success();
	assert_eq!(
		text(&assert.get_output().stdout),
		"[greeting]\nname = \"you\" # file\n\n[run]\nage = \"1d\" # default\n"
	);
}

#[test]
fn config_show_of_a_bad_file_exits_config() {
	let unknown = bad_config_show("[greeting]\nnope = 1\n");
	assert!(unknown.starts_with("error: "), "{unknown}");
	assert!(unknown.contains(" line 2: unknown key nope"), "{unknown}");
	let wrong_type = bad_config_show(WRONG_TYPE_AGE);
	assert!(wrong_type.starts_with("error: "), "{wrong_type}");
	assert!(
		wrong_type.contains(" line 2: age has the wrong type"),
		"{wrong_type}"
	);
}

#[test]
fn broken_config_warns_and_the_run_goes_on() {
	let scratch = Scratch::new();
	written_config(&scratch, "[run]\nage = = 1\n");
	let assert = scratch.exec().args(["--", "true"]).assert().success();
	let err = text(&assert.get_output().stderr);
	assert!(err.starts_with("warning: "), "{err}");
	assert!(err.contains("line 2 is not valid toml"), "{err}");
}

#[test]
fn report_with_broken_config_warns_and_finds_the_run() {
	let scratch = Scratch::new();
	let _recorded = scratch.exec().args(["--", "true"]).assert().success();
	written_config(&scratch, WRONG_TYPE_AGE);
	let assert = scratch
		.demo()
		.args(["report", "exec"])
		.assert()
		.code(PASSED_EXIT);
	let output = assert.get_output();
	assert_eq!(
		text(&output.stderr),
		format!(
			"warning: {} line 2: age has the wrong type\n",
			config_file(&scratch).display()
		)
	);
	let stdout = text(&output.stdout);
	assert!(
		stdout.lines().any(|line| line.starts_with("OK true ")),
		"{stdout}"
	);
}
