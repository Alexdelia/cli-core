use std::fs;
use std::os::unix::fs::PermissionsExt as _;

use app::Exit;
use app::test_support::sandbox::Sandbox;
use ui::test_support::captured::failing;

use crate::test_support::config_run::{config_run, config_run_on};
use crate::test_support::demo_schema::DemoSchema;
use crate::test_support::located_sandbox::{config_file, located_sandbox, write_config};
use crate::test_support::unresolvable_schema::{STORE_PLACEHOLDER, UnresolvableSchema};
use crate::{ConfigCommand, ConfigView as _, InitError, SchemaView};

const DEMO_VIEW: SchemaView<DemoSchema> = SchemaView::new(());

fn init(sandbox: &Sandbox) -> (Exit, String, String) {
	config_run(ConfigCommand::Init, &DEMO_VIEW, sandbox)
}

#[test]
fn init_writes_the_template_once() {
	let sandbox = located_sandbox().unwrap();
	let (exit, out, err) = init(&sandbox);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		fs::read_to_string(config_file(&sandbox)).unwrap(),
		DEMO_VIEW.template()
	);
	assert_eq!(out, "");
	assert_eq!(err, "");
	assert!(!sandbox.app_root().exists());
	assert_eq!(init(&sandbox).0, Exit::CantCreate);
}

#[test]
fn init_refuses_an_existing_file() {
	let sandbox = located_sandbox().unwrap();
	write_config(&sandbox, "[run]\nage = \"2d\"\n").unwrap();
	let (exit, out, err) = init(&sandbox);
	let file = config_file(&sandbox);
	assert_eq!(exit, Exit::from(&InitError::Exists { file: file.clone() }));
	assert_eq!(exit.code(), 73_i32);
	assert_eq!(out, "");
	assert!(err.contains(&*file.to_string_lossy()), "{err}");
	assert!(err.contains("already exists"), "{err}");
	assert_eq!(fs::read_to_string(file).unwrap(), "[run]\nage = \"2d\"\n");
}

#[test]
fn init_without_any_location_is_config_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = init(&sandbox);
	assert_eq!(exit, Exit::Config);
	assert!(err.contains("XDG_CONFIG_HOME is not set"), "{err}");
	assert!(err.contains("HOME is not set"), "{err}");
}

#[test]
fn init_under_a_file_cannot_create_the_directory() {
	let mut sandbox = Sandbox::new().unwrap();
	let blocker = sandbox.dir.path().join("blocker");
	fs::write(&blocker, "").unwrap();
	sandbox.env.config_home = Some(blocker);
	let (exit, _, err) = init(&sandbox);
	assert_eq!(exit, Exit::CantCreate);
	assert!(err.contains("cannot create"), "{err}");
}

#[test]
fn init_in_a_read_only_directory_is_io_error() {
	let sandbox = located_sandbox().unwrap();
	let dir = config_file(&sandbox).parent().unwrap().to_path_buf();
	fs::create_dir_all(&dir).unwrap();
	fs::set_permissions(&dir, fs::Permissions::from_mode(0o555)).unwrap();
	let (exit, _, err) = init(&sandbox);
	assert_eq!(exit, Exit::IoError);
	assert!(err.contains("cannot write"), "{err}");
}

#[test]
fn init_error_report_failure_is_io_error() {
	let sandbox = Sandbox::new().unwrap();
	let mut stdio = failing(None, Some(0));
	assert_eq!(
		config_run_on(ConfigCommand::Init, &DEMO_VIEW, &sandbox, &mut stdio),
		Exit::IoError
	);
}

#[test]
fn init_writes_the_placeholder_of_an_unresolvable_schema() {
	let sandbox = located_sandbox().unwrap();
	let view = SchemaView::<UnresolvableSchema>::new(());
	let (exit, _, err) = config_run(ConfigCommand::Init, &view, &sandbox);
	assert_eq!(exit, Exit::Ok);
	assert_eq!(err, "");
	assert_eq!(
		fs::read_to_string(config_file(&sandbox)).unwrap(),
		format!("[store]\n# dir = \"{STORE_PLACEHOLDER}\"\n")
	);
}
