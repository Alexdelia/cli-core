use crate::scratch::{Scratch, text};

#[test]
fn hello_greets_on_stdout() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("hello").assert().success();
	let output = assert.get_output();
	assert_eq!(text(&output.stdout), "hello\n");
	assert_eq!(text(&output.stderr), "");
}

#[test]
fn hello_writes_no_run_dir() {
	let scratch = Scratch::new();
	let _assert = scratch.demo().arg("hello").assert().success();
	assert!(!scratch.app_root().exists());
}
