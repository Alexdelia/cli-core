use std::ffi::OsString;

use super::target::{argument_list, executable};
use crate::program::Program;

#[test]
fn executable_is_the_first_word_of_argv() {
	let program = Program::new("demo", "/").arg("one");
	assert_eq!(executable(&program), "demo");
}

#[test]
fn argument_list_is_argv_after_the_executable() {
	let program = Program::new("demo", "/").arg_list(["one", "two"]);
	assert_eq!(argument_list(&program), ["one", "two"]);
}

#[test]
fn argument_list_is_empty_for_a_bare_program() {
	assert_eq!(
		argument_list(&Program::new("demo", "/")),
		Vec::<OsString>::new()
	);
}

#[test]
fn prefix_goes_before_the_executable() {
	let program = Program::new("demo", "/").prefixed(["wrapper"]);
	assert_eq!(executable(&program), "wrapper");
	assert_eq!(argument_list(&program), ["demo"]);
}
