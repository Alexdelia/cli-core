use super::env_name::env_name;
use crate::test_support::shown::plain;

#[test]
fn env_name_alone_shows_control_character() {
	assert_eq!(plain(env_name("A\tB")), "A\\tB");
}
