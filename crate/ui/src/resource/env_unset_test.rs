use super::env_unset::env_unset;
use crate::test_support::shown::plain;

#[test]
fn unset_env_name_shows_control_character() {
	assert_eq!(plain(env_unset("A\tB")), "A\\tB is not set");
}
