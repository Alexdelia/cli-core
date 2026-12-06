use super::value::value;
use crate::test_support::shown::{markup, plain};

#[test]
fn value_shows_control_character() {
	assert_eq!(plain(value("a\tb")), "a\\tb");
	assert_eq!(markup(value("x")), "{value}x{/}");
}
