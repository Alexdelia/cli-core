use serde_json::json;

use super::cache_key::cache_key;
use crate::test_support::shown::{markup, plain};

#[test]
fn cache_key_shows_its_short_form() {
	assert_eq!(plain(cache_key("0123456789ab")), "0123456789ab");
	assert_eq!(
		markup(cache_key("0123456789ab")),
		"{cache_key}0123456789ab{/}"
	);
}

#[test]
fn cache_key_hides_a_control_character() {
	assert_eq!(plain(cache_key("ab\ncd")), "ab\\ncd");
}

#[test]
fn cache_key_keeps_its_wire_name() {
	let fragment = cache_key("0123456789ab");
	assert_eq!(fragment.path(), "cache_key");
	assert_eq!(fragment.value(), &json!("0123456789ab"));
}
