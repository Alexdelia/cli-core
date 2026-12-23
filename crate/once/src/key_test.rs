use crate::Key;
use crate::test_support::sample_key;

#[test]
fn key_parses_only_its_displayed_form() {
	let key = sample_key("lint");
	let text = key.to_string();
	assert_eq!(text.len(), 32);
	assert_eq!(Key::parse(&text), Some(key));
	assert_eq!(Key::parse(&text.repeat(2)), None);
	assert_eq!(Key::parse("../x"), None);
}

#[test]
fn key_serializes_as_its_displayed_form() {
	let key = sample_key("lint");
	let text = serde_json::to_string(&key).unwrap();
	assert_eq!(text, format!("\"{key}\""));
	assert_eq!(serde_json::from_str::<Key>(&text).unwrap(), key);
}
