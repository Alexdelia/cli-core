use std::path::Path;

use serde::de::DeserializeOwned;

use crate::ConfigError;

pub trait Schema: Sized {
	type Env;
	type Raw: DeserializeOwned + Default;

	fn default_entry_list(env: &Self::Env) -> Vec<(&'static str, toml::Value)>;

	fn entry_list(&self) -> Vec<(&'static str, toml::Value)>;

	fn resolve(raw: Self::Raw, file: &Path, env: &Self::Env) -> Result<Self, ConfigError>;
}
