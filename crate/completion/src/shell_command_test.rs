use std::path::PathBuf;

use app::test_support::sandbox::Sandbox;
use app::{AppId, Exit};
use clap::Parser;
use clap::error::ErrorKind;
use ui::test_support::captured::{captured, failing};

use crate::{ShellCommand, ShellKind, shell_command};

const EXTRA: &str = "demo_extra() {\n\t:\n}\n";

#[derive(Debug, Parser)]
struct ShellCli {
	#[command(subcommand)]
	command: ShellCommand,
}

fn parsed(word_list: &[&str]) -> Result<ShellCommand, ErrorKind> {
	ShellCli::try_parse_from(word_list)
		.map(|cli| cli.command)
		.map_err(|error| error.kind())
}

fn init(complete_alias: &str) -> ShellCommand {
	ShellCommand::Init {
		complete_alias: PathBuf::from(complete_alias),
		shell: ShellKind::Bash,
	}
}

#[test]
fn shell_init_parses_the_shell_and_the_alias_script() {
	assert_eq!(
		parsed(&["demo", "init", "bash", "--complete-alias", "/x"]),
		Ok(init("/x"))
	);
}

#[test]
fn shell_init_without_complete_alias_is_usage_error() {
	assert_eq!(
		parsed(&["demo", "init", "bash"]),
		Err(ErrorKind::MissingRequiredArgument)
	);
}

#[test]
fn relative_complete_alias_is_refused() {
	assert_eq!(
		parsed(&["demo", "init", "bash", "--complete-alias", "x"]),
		Err(ErrorKind::ValueValidation)
	);
}

#[test]
fn shell_init_bash_writes_registration() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured(None);
	let exit = shell_command(init("/x"), &[EXTRA], sandbox.context(&mut captured.stdio));
	assert_eq!(exit, Exit::Ok);
	let script = captured.out.text().unwrap();
	assert!(script.contains("source '/x'\n"), "{script}");
	assert!(
		script.contains("demo_register_alias_completion() {"),
		"{script}"
	);
	assert!(script.ends_with(EXTRA), "{script}");
	assert_eq!(captured.err.text().unwrap(), "");
	assert!(!sandbox.app_root().exists());
}

#[test]
fn shell_init_follows_the_context_app() {
	let mut sandbox = Sandbox::new().unwrap();
	sandbox.env.app = AppId {
		name: "my-app",
		..sandbox.env.app
	};
	let mut captured = captured(None);
	let exit = shell_command(init("/x"), &[], sandbox.context(&mut captured.stdio));
	assert_eq!(exit, Exit::Ok);
	let script = captured.out.text().unwrap();
	assert!(
		script.contains("my_app_register_alias_completion() {"),
		"{script}"
	);
}

#[test]
fn shell_init_with_failing_writer_is_io_error() {
	let sandbox = Sandbox::new().unwrap();
	let mut stdio = failing(Some(0), None);
	assert_eq!(
		shell_command(init("/x"), &[], sandbox.context(&mut stdio)),
		Exit::IoError
	);
}
