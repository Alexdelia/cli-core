use std::io::Write as _;

use super::shared_buffer::SharedBuffer;

#[test]
fn clone_shares_the_written_text_and_offset() {
	let buffer = SharedBuffer::default();
	let mut writer = buffer.clone();
	writer.write_all(b"ok").unwrap();
	writer.write_all(b"!").unwrap();
	writer.flush().unwrap();
	assert_eq!(buffer.text().as_deref(), Some("ok!"));
	assert_eq!(buffer.write_offset_list(), [0, 2]);
}

#[test]
fn invalid_utf8_has_no_text() {
	let mut buffer = SharedBuffer::default();
	buffer.write_all(&[0xff]).unwrap();
	assert_eq!(buffer.text(), None);
}
