use crate::StyleKey;

#[test]
fn style_key_serializes_as_a_string() {
	let key = StyleKey::new("demo.name");
	let encoded = serde_json::to_string(&key).unwrap();
	assert_eq!(encoded, r#""demo.name""#);
	assert_eq!(serde_json::from_str::<StyleKey>(&encoded).unwrap(), key);
	assert_eq!(key.as_str(), "demo.name");
}

#[test]
fn style_key_splits_group_and_last_segment() {
	let nested = StyleKey::new("demo.state.ok");
	assert_eq!(nested.group(), "demo.state");
	assert_eq!(nested.last_segment(), "ok");
	let flat = StyleKey::new("label");
	assert_eq!(flat.group(), "");
	assert_eq!(flat.last_segment(), "label");
}
