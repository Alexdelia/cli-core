use std::io;

use super::AskError;

#[test]
fn no_terminal_is_not_connected() {
	let error = io::Error::from(AskError::NoTerminal);
	assert_eq!(error.kind(), io::ErrorKind::NotConnected);
}

#[test]
fn interrupted_round_trips_through_io() {
	let error = io::Error::from(AskError::Interrupted);
	assert_eq!(error.kind(), io::ErrorKind::Interrupted);
	assert_eq!(format!("{:?}", AskError::from(error)), "Interrupted");
}

#[test]
fn io_error_passes_through() {
	let error = io::Error::from(AskError::Io(io::Error::from(io::ErrorKind::BrokenPipe)));
	assert_eq!(error.kind(), io::ErrorKind::BrokenPipe);
	let back = AskError::from(error);
	assert!(
		matches!(&back, AskError::Io(inner) if inner.kind() == io::ErrorKind::BrokenPipe),
		"{back:?}"
	);
}
