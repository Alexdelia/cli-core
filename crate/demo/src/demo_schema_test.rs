use std::path::{Path, PathBuf};
use std::time::Duration;

use cli_core::config::{ConfigError, Schema as _};
use toml::Value;

use crate::demo_schema::{DemoRaw, DemoSchema};

const FILE: &str = "/c/demo/config.toml";

fn raw(text: &str) -> DemoRaw {
	toml::from_str(text).unwrap()
}

fn resolved(text: &str) -> Result<DemoSchema, ConfigError> {
	DemoSchema::resolve(raw(text), Path::new(FILE), &())
}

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

#[test]
fn missing_keys_resolve_to_the_default() {
	assert_eq!(resolved(""), Ok(DemoSchema::default()));
	assert_eq!(DemoSchema::default().age(), Duration::from_hours(24));
}

#[test]
fn file_keys_override_the_default() {
	let schema = resolved("[greeting]\nname = \"you\"\n[run]\nage = \"2h\"\n").unwrap();
	assert_eq!(
		schema.entry_list(),
		[
			("greeting.name", Value::String("you".to_owned())),
			("run.age", Value::String("2h".to_owned())),
		]
	);
}

#[test]
fn empty_name_is_rejected() {
	assert_eq!(
		resolved("[greeting]\nname = \"\"\n"),
		Err(ConfigError::Empty {
			file: PathBuf::from(FILE),
			key: "greeting.name"
		})
	);
}

#[test]
fn age_below_the_floor_is_rejected() {
	assert_eq!(
		resolved("[run]\nage = \"59m\"\n"),
		Err(ConfigError::TooShort {
			file: PathBuf::from(FILE),
			floor: Duration::from_hours(1),
			key: "run.age",
			value: "59m".to_owned()
		})
	);
}
