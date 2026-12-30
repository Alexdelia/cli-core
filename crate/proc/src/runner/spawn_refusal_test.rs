use std::io;

use super::{SpawnError, SpawnErrorKind, spawn_refusal_help, spawn_refusal_prose};
use crate::test_support::plain_prose::plain_prose;

fn argv() -> Vec<String> {
	vec!["demo".to_owned(), "build".to_owned()]
}

#[test]
fn refusal_names_the_command_and_the_io_error() {
	let error = SpawnError::from_io(io::Error::from(io::ErrorKind::NotFound));
	assert_eq!(
		plain_prose(spawn_refusal_prose(&argv(), &error)),
		"cannot run demo build: entity not found"
	);
	assert_eq!(spawn_refusal_help(&error), None);
}

#[test]
fn unrecorded_refusal_names_the_command_only() {
	let error = SpawnError {
		kind: SpawnErrorKind::Unrecorded,
		source: io::Error::from(io::ErrorKind::NotFound),
	};
	assert_eq!(
		plain_prose(spawn_refusal_prose(&argv(), &error)),
		"no recorded run of demo build"
	);
}
