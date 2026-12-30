use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt as _;

use crate::exit_code::UNAVAILABLE_EXIT;
use crate::scratch::{Scratch, text};

const READ_ONLY: u32 = 0o555;

#[test]
fn doctor_finds_bash_on_the_path() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("doctor").assert().success();
	let out = text(&assert.get_output().stdout);
	assert!(out.starts_with("OK bash "), "{out}");
	assert!(out.contains("OK 1|0/1 "), "{out}");
}

#[test]
fn doctor_reports_missing_with_empty_path() {
	let scratch = Scratch::new();
	let assert = scratch
		.demo()
		.arg("doctor")
		.env("PATH", "")
		.assert()
		.code(UNAVAILABLE_EXIT);
	let output = assert.get_output();
	let stdout = text(&output.stdout);
	let stdout_line_list: Vec<&str> = stdout.lines().collect();
	assert_eq!(stdout_line_list.len(), 2, "{stdout}");
	assert!(stdout_line_list[0].starts_with("KO bash "), "{stdout}");
	assert!(stdout_line_list[1].starts_with("KO 0|1/1 "), "{stdout}");
	let stderr = text(&output.stderr);
	assert_eq!(
		stderr,
		"error: not on PATH\nhelp: install bash with the distro package manager\n"
	);
	let event_text = fs::read_to_string(scratch.latest_event_file()).unwrap();
	assert!(event_text.lines().all(|line| ui::decode(line).is_ok()));
	assert!(event_text.lines().count() > 2, "{event_text}");
}

#[test]
fn doctor_goes_on_without_a_log_in_an_unwritable_tmpdir() {
	let scratch = Scratch::new();
	let read_only = scratch.path().join("read-only");
	fs::create_dir_all(&read_only).unwrap();
	fs::set_permissions(&read_only, Permissions::from_mode(READ_ONLY)).unwrap();
	let assert = scratch
		.demo()
		.arg("doctor")
		.env("TMPDIR", &read_only)
		.assert()
		.success();
	let output = assert.get_output();
	let stdout = text(&output.stdout);
	assert!(stdout.starts_with("OK bash "), "{stdout}");
	let stderr = text(&output.stderr);
	assert_eq!(stderr.lines().count(), 1, "{stderr}");
	assert!(stderr.contains(&*read_only.to_string_lossy()), "{stderr}");
}
