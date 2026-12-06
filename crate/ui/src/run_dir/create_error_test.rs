use std::io;
use std::path::PathBuf;

use super::create_error::CreateError;
use crate::test_support::shown::markup_line;
use crate::{Piece, StyledLine, Tone};

fn refused() -> CreateError {
	CreateError {
		dir: PathBuf::from("/tmp/demo-1/log"),
		source: io::Error::from(io::ErrorKind::PermissionDenied),
	}
}

#[test]
fn create_error_names_the_dir_and_the_cause() {
	assert_eq!(
		refused().to_string(),
		"cannot create run log in /tmp/demo-1/log: permission denied"
	);
}

#[test]
fn create_error_dir_and_cause_are_each_a_fragment() {
	let line = StyledLine {
		piece_list: vec![Piece::Prose(refused().prose())],
		tone: Tone::Normal,
	};
	assert_eq!(
		markup_line(&line),
		"cannot create run log in {path.file}/tmp/demo-1/log{/}: {io_error}permission denied{/}"
	);
}
