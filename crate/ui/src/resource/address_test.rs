use super::address::address;
use crate::test_support::shown::plain;

#[test]
fn address_shows_control_character() {
	assert_eq!(plain(address("http://h/\t")), "http://h/\\t");
}
