use std::path::Path;

use toml::{Table, Value};

use crate::{ConfigError, Schema};

pub(crate) const STORE_KEY: &str = "store.dir";
pub(crate) const STORE_PLACEHOLDER: &str = "$DEMO_HOME/store";
pub(crate) const UNSET_LIST: [&str; 2] = ["DEMO_HOME", "HOME"];

#[derive(Debug)]
pub(crate) struct UnresolvableSchema;

impl Schema for UnresolvableSchema {
	type Env = ();
	type Raw = Table;

	fn default_entry_list(_env: &()) -> Vec<(&'static str, Value)> {
		vec![(STORE_KEY, Value::String(STORE_PLACEHOLDER.to_owned()))]
	}

	fn entry_list(&self) -> Vec<(&'static str, Value)> {
		Self::default_entry_list(&())
	}

	fn resolve(_raw: Table, _file: &Path, _env: &()) -> Result<Self, ConfigError> {
		Err(no_default())
	}
}

pub(crate) fn no_default() -> ConfigError {
	ConfigError::NoDefault {
		key: STORE_KEY,
		unset_list: UNSET_LIST.to_vec(),
	}
}
