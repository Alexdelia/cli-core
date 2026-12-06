use std::fs::File;
use std::io::{self, Write as _};
use std::os::fd::{AsRawFd as _, OwnedFd};

use super::failing_writer::FailingWriter;
use super::shared_buffer::SharedBuffer;

#[test]
fn writer_records_each_accepted_write_then_fails() {
	let accepted = SharedBuffer::default();
	let mut writer = FailingWriter::recording(1, accepted.clone());
	writer.write_all(b"kept").unwrap();
	writer.flush().unwrap();
	let error = writer.write_all(b"lost").unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::StorageFull);
	assert_eq!(accepted.text().unwrap(), "kept");
}

#[test]
fn writer_over_a_file_keeps_its_fd_and_budget() {
	let (_reader, pipe) = io::pipe().unwrap();
	let raw = pipe.as_raw_fd();
	let mut writer = FailingWriter::recording(0, File::from(OwnedFd::from(pipe)));
	assert_eq!(writer.as_raw_fd(), raw);
	let error = writer.write_all(b"x").unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::StorageFull);
}

#[test]
fn accepts_up_to_budget_then_fails() {
	let mut writer = FailingWriter::after_byte(3);
	assert_eq!(writer.write(b"abcdef").unwrap(), 3);
	let _error = writer.write(b"d").unwrap_err();
	writer.flush().unwrap();
}
