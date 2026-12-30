use std::env;
use std::fs::{self, File, Permissions};
use std::os::fd::AsRawFd as _;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};

use assert_cmd::Command;

use crate::exit_code::PASSED_EXIT;
use crate::sandboxed_program::sandboxed_command;
use crate::scratch::Scratch;

const COMMAND_EXIT: i32 = 3;
const READ_EXECUTE: u32 = 0o755;
const SESSION_PROBE: &str = r#"
read -r pid _ _ _ group session _ </proc/$$/stat
[ "$pid" = "$group" ] && [ "$pid" = "$session" ] && echo leader
exit 3
"#;

fn program_on_path(name: &str) -> PathBuf {
	env::split_paths(&env::var_os("PATH").unwrap())
		.map(|directory| directory.join(name))
		.find(|path| path.is_file())
		.unwrap()
}

fn write_script(path: &Path, script: &str) {
	let bash = program_on_path("bash");
	let content = format!("#!{bash}\n{script}\n", bash = bash.display());
	fs::write(path, content).unwrap();
	fs::set_permissions(path, Permissions::from_mode(READ_EXECUTE)).unwrap();
}

fn bin_with_only_bash(scratch: &Scratch) -> PathBuf {
	let bin = scratch.path().join("bin");
	fs::create_dir_all(&bin).unwrap();
	symlink(program_on_path("bash"), bin.join("bash")).unwrap();
	bin
}

fn assert_leads_its_session(scratch: &Scratch, mut command: Command) {
	let _assert = command
		.args(["--", "bash", "-c", SESSION_PROBE])
		.assert()
		.code(COMMAND_EXIT);
	assert_eq!(
		fs::read_to_string(scratch.latest_task_log("bash")).unwrap(),
		"leader\n"
	);
}

#[test]
fn application_needs_no_setsid_on_the_path() {
	let scratch = Scratch::new();
	let mut command = scratch.exec();
	let _configured = command.env("PATH", bin_with_only_bash(&scratch));
	assert_leads_its_session(&scratch, command);
}

#[test]
fn foreign_setsid_on_the_path_is_never_started() {
	let scratch = Scratch::new();
	let bin = bin_with_only_bash(&scratch);
	write_script(
		&bin.join("setsid"),
		": >\"$0.started\"\necho 'Usage: setsid [-c] PROG ARGS' >&2\nexit 1",
	);
	let mut command = scratch.exec();
	let _configured = command.env("PATH", &bin);
	assert_leads_its_session(&scratch, command);
	assert!(!bin.join("setsid.started").exists());
}

fn exec_of_the_open(executable: &File, scratch: &Scratch) -> Command {
	let path = format!("/proc/self/fd/{fd}", fd = executable.as_raw_fd());
	let mut command = sandboxed_command(Command::new(path), scratch.path());
	let _configured = command.arg("exec").env("PATH", bin_with_only_bash(scratch));
	command
}

#[test]
fn application_still_launches_when_its_executable_is_deleted() {
	let scratch = Scratch::new();
	let copy = scratch.path().join("demo");
	let _length = fs::copy(env!("CARGO_BIN_EXE_demo"), &copy).unwrap();
	let running = File::open(&copy).unwrap();
	fs::remove_file(&copy).unwrap();
	assert_leads_its_session(&scratch, exec_of_the_open(&running, &scratch));
}

#[test]
fn application_never_launches_through_what_replaced_its_executable() {
	let scratch = Scratch::new();
	let copy = scratch.path().join("demo");
	let _length = fs::copy(env!("CARGO_BIN_EXE_demo"), &copy).unwrap();
	let running = File::open(&copy).unwrap();
	fs::remove_file(&copy).unwrap();
	write_script(&copy, ": >\"$0.started\"\nexit 113");
	assert_leads_its_session(&scratch, exec_of_the_open(&running, &scratch));
	assert!(!scratch.path().join("demo.started").exists());
}

#[test]
fn application_started_by_an_application_launches_too() {
	let scratch = Scratch::new();
	let _assert = scratch
		.exec()
		.args(["--", env!("CARGO_BIN_EXE_demo"), "exec", "--"])
		.args(["bash", "-c", "[ -n \"$BASH\" ]"])
		.assert()
		.code(PASSED_EXIT);
}
