use std::io;

use super::{SpawnError, SpawnErrorKind};

#[test]
fn spawn_error_kind_follows_errno() {
	let kind = |errno| SpawnError::from_io(io::Error::from_raw_os_error(errno)).kind;
	assert_eq!(kind(2_i32), SpawnErrorKind::NotFound);
	assert_eq!(kind(13_i32), SpawnErrorKind::NotExecutable);
	assert_eq!(kind(8_i32), SpawnErrorKind::Other);
	assert_eq!(kind(1_i32), SpawnErrorKind::Other);
}

#[test]
fn other_keeps_its_source() {
	let error = SpawnError::other(io::Error::from(io::ErrorKind::OutOfMemory));
	assert_eq!(error.kind, SpawnErrorKind::Other);
	assert_eq!(error.source.kind(), io::ErrorKind::OutOfMemory);
}
