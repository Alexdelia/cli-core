use toml::Value;

use super::demo_schema::DemoSchema;
use crate::Schema as _;

#[test]
fn default_entry_list_is_the_default_config() {
	assert_eq!(
		DemoSchema::default_entry_list(&()),
		[
			("greeting.name", Value::String("world".to_owned())),
			("run.age", Value::String("1d".to_owned())),
		]
	);
}
