use std::fs;

use app::Exit;
use app::test_support::sandbox::Sandbox;
use ui::test_support::captured::closed_stdout;

use crate::ConfigCommand;
use crate::SchemaView;
use crate::test_support::config_run::{config_run, config_run_on};
use crate::test_support::demo_schema::DemoSchema;
use crate::test_support::located_sandbox::{config_file, located_sandbox, write_config};

const DEMO_VIEW: SchemaView<DemoSchema> = SchemaView::new(());

fn show(sandbox: &Sandbox) -> (Exit, String, String) {
	config_run(ConfigCommand::Show, &DEMO_VIEW, sandbox)
}

#[test]
fn show_marks_default_and_file_origin() {
	let sandbox = located_sandbox().unwrap();
	write_config(&sandbox, "[run]\nage = \"2d\"\n").unwrap();
	let (exit, out, err) = show(&sandbox);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		out,
		"[greeting]\nname = \"world\" # default\n\n[run]\nage = \"2d\" # file\n"
	);
	assert_eq!(err, "");
	assert!(!sandbox.app_root().exists());
}

#[test]
fn show_without_a_file_is_all_default() {
	let sandbox = located_sandbox().unwrap();
	let (exit, out, _) = show(&sandbox);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(out.matches("# default").count(), 2, "{out}");
}

fn show_stderr(sandbox: &Sandbox, text: &str) -> String {
	write_config(sandbox, text).unwrap();
	let (exit, out, err) = show(sandbox);
	assert_eq!(exit, Exit::Config);
	assert_eq!(exit.code(), 78_i32);
	assert_eq!(out, "");
	assert!(
		err.contains(&*config_file(sandbox).to_string_lossy()),
		"{err}"
	);
	err
}

#[test]
fn show_names_the_file_and_line_of_an_unknown_key() {
	let sandbox = located_sandbox().unwrap();
	let err = show_stderr(&sandbox, "[run]\nagee = \"1d\"\n");
	assert!(err.contains("line 2: unknown key agee"), "{err}");
}

#[test]
fn show_names_the_file_and_line_of_a_wrong_type() {
	let sandbox = located_sandbox().unwrap();
	let err = show_stderr(&sandbox, "[run]\nage = 7\n");
	assert!(err.contains("line 2: age has the wrong type"), "{err}");
}

#[test]
fn show_syntax_error_names_the_line() {
	let sandbox = located_sandbox().unwrap();
	let err = show_stderr(&sandbox, "[run]\nage = = 1\n");
	assert!(err.contains("line 2 is not valid toml"), "{err}");
}

#[test]
fn show_names_the_file_and_key_of_a_bad_duration() {
	let sandbox = located_sandbox().unwrap();
	let err = show_stderr(&sandbox, "[run]\nage = \"soon\"\n");
	assert!(
		err.contains("run.age is soon\nhelp: write a count and a unit"),
		"{err}"
	);
}

#[test]
fn show_names_the_key_of_a_too_long_duration() {
	let sandbox = located_sandbox().unwrap();
	let err = show_stderr(&sandbox, "[run]\nage = \"4000d\"\n");
	assert!(err.contains("run.age is 4000d, longer than 3650d"), "{err}");
}

#[test]
fn show_names_the_key_of_an_empty_name() {
	let sandbox = located_sandbox().unwrap();
	let err = show_stderr(&sandbox, "[greeting]\nname = \"\"\n");
	assert!(err.contains("greeting.name is empty"), "{err}");
}

#[test]
fn show_without_any_location_is_config_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, out, err) = show(&sandbox);
	assert_eq!(exit, Exit::Config);
	assert_eq!(out, "");
	assert!(err.contains("XDG_CONFIG_HOME is not set"), "{err}");
}

#[test]
fn show_unreadable_file_is_config_exit() {
	let sandbox = located_sandbox().unwrap();
	fs::create_dir_all(config_file(&sandbox)).unwrap();
	let (exit, _, err) = show(&sandbox);
	assert_eq!(exit, Exit::Config);
	assert!(err.contains("cannot read"), "{err}");
}

#[test]
fn show_into_a_closed_pipe_is_io_error() {
	let sandbox = located_sandbox().unwrap();
	let (mut stdio, _) = closed_stdout();
	assert_eq!(
		config_run_on(ConfigCommand::Show, &DEMO_VIEW, &sandbox, &mut stdio),
		Exit::IoError
	);
}
