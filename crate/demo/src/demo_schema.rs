use std::path::Path;
use std::time::Duration;

use cli_core::config::validator::{duration, non_empty};
use cli_core::config::{ConfigError, Schema, format_duration};
use serde::Deserialize;
use toml::Value;

const NAME_KEY: &str = "greeting.name";
const AGE_KEY: &str = "run.age";
const DEFAULT_NAME: &str = "world";
const DEFAULT_AGE: Duration = Duration::from_hours(24);
const AGE_FLOOR: Duration = Duration::from_hours(1);
const AGE_CAP: Duration = Duration::from_hours(87_600);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DemoSchema {
	age: Duration,
	name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub(crate) struct DemoRaw {
	greeting: RawGreeting,
	run: RawRun,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawGreeting {
	name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawRun {
	age: Option<String>,
}

impl DemoSchema {
	pub(crate) const fn age(&self) -> Duration {
		self.age
	}
}

impl Default for DemoSchema {
	fn default() -> Self {
		Self {
			age: DEFAULT_AGE,
			name: DEFAULT_NAME.to_owned(),
		}
	}
}

impl Schema for DemoSchema {
	type Env = ();
	type Raw = DemoRaw;

	fn default_entry_list(_schema_env: &()) -> Vec<(&'static str, Value)> {
		Self::default().entry_list()
	}

	fn entry_list(&self) -> Vec<(&'static str, Value)> {
		vec![
			(NAME_KEY, Value::String(self.name.clone())),
			(AGE_KEY, Value::String(format_duration(self.age))),
		]
	}

	fn resolve(raw: DemoRaw, file: &Path, _schema_env: &()) -> Result<Self, ConfigError> {
		let name = raw.greeting.name.map_or_else(
			|| Ok(DEFAULT_NAME.to_owned()),
			|name| non_empty(file, NAME_KEY, name),
		)?;
		let age = raw.run.age.map_or(Ok(DEFAULT_AGE), |text| {
			duration(file, AGE_KEY, &text, AGE_FLOOR, AGE_CAP)
		})?;
		Ok(Self { age, name })
	}
}
