use std::io;

use ui::{Piece, Plain, Prose, Serializer as _, StyledLine, THEME, Tone};

use super::{SpawnError, SpawnErrorKind, spawn_refusal_prose};

fn shown(prose: Prose) -> String {
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Prose(prose)],
		tone: Tone::Normal,
	})
}

fn argv() -> Vec<String> {
	vec!["demo".to_owned(), "build".to_owned()]
}

#[test]
fn refusal_names_the_command_and_the_io_error() {
	let error = SpawnError::from_io(io::Error::from(io::ErrorKind::NotFound));
	assert_eq!(
		shown(spawn_refusal_prose(&argv(), &error)),
		"cannot run demo build: entity not found"
	);
}

#[test]
fn unrecorded_refusal_names_the_command_only() {
	let error = SpawnError {
		kind: SpawnErrorKind::Unrecorded,
		source: io::Error::from(io::ErrorKind::NotFound),
	};
	assert_eq!(
		shown(spawn_refusal_prose(&argv(), &error)),
		"no recorded run of demo build"
	);
}
