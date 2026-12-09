use crate::scratch::{Scratch, text};

#[test]
fn doctor_finds_bash_on_the_path() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("doctor").assert().success();
	let out = text(&assert.get_output().stdout);
	assert!(out.starts_with("OK bash "), "{out}");
	assert!(out.contains("OK 1|0/1 "), "{out}");
}
