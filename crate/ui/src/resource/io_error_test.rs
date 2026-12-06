use std::io;

use super::io_error::io_error;
use crate::test_support::shown::plain;

#[test]
fn io_error_message_shows_control_character() {
	assert_eq!(plain(io_error(&io::Error::other("a\nb"))), "a\\nb");
}
