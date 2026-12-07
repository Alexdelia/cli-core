use std::path::PathBuf;

use proc::Program;

use super::sandbox::{BINARY, BINARY_FOUND, NO_DETACH, NO_TERMINATE};

#[test]
fn inert_callbacks_succeed() {
	assert_eq!(BINARY_FOUND().unwrap(), PathBuf::from(BINARY));
	assert!(!NO_DETACH(&Program::new("demo", "/")).unwrap().exited());
	NO_TERMINATE(1).unwrap();
}
