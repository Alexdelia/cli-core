use crate::scratch::{Scratch, text};

const VERSION_LINE: &str = concat!("demo ", env!("CARGO_PKG_VERSION"), "\n");

#[test]
fn version_prints_name_and_crate_version() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("--version").assert().success();
	assert_eq!(text(&assert.get_output().stdout), VERSION_LINE);
}

#[test]
fn short_version_flag_prints_the_same_line() {
	let scratch = Scratch::new();
	let assert = scratch.demo().arg("-V").assert().success();
	assert_eq!(text(&assert.get_output().stdout), VERSION_LINE);
}
