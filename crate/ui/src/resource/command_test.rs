use serde_json::json;

use super::command::command;
use crate::test_support::shown::plain;

#[test]
fn command_quotes_each_argument() {
	assert_eq!(
		plain(command(&["git", "commit", "--message", "it's done"])),
		"git commit --message \"it's done\""
	);
}

#[test]
fn command_shows_control_character_of_quoted_argument() {
	assert_eq!(
		plain(command(&["echo", "a\nb", "c\0d"])),
		"echo 'a\\nb' c\\x00d"
	);
}

#[test]
fn command_keeps_raw_text_on_the_wire() {
	assert_eq!(command(&["a\nb"]).value(), &json!(["a\nb"]));
}
