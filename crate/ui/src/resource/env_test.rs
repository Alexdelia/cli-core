use super::env::env;
use crate::test_support::shown::plain;

#[test]
fn env_name_and_value_show_control_character() {
	assert_eq!(plain(env("A\tB", "x\ny")), "A\\tB=x\\ny");
}
