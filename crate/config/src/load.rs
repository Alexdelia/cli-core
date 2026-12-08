use std::fs;
use std::io;
use std::path::Path;

use app::AppId;
use serde::de::DeserializeOwned;
use toml::Table;

use crate::toml_error::config_error;
use crate::{ConfigEnv, ConfigError, Loaded, Origin, Schema, file_path};

pub fn load<S>(app: AppId, env: &ConfigEnv, schema_env: &S::Env) -> Result<Loaded<S>, ConfigError>
where
	S: Schema,
{
	let file = file_path(app, env).ok_or(ConfigError::NoLocation)?;
	let existing = read_existing(&file)?;
	let (table, raw) = existing.as_deref().map_or_else(
		|| Ok((Table::new(), S::Raw::default())),
		|text| Ok((parsed(text, &file)?, parsed(text, &file)?)),
	)?;
	let config = S::resolve(raw, &file, schema_env)?;
	let origin = config
		.entry_list()
		.into_iter()
		.map(|(key, _)| (key, Origin::of(key, &table)))
		.collect();
	Ok(Loaded {
		config,
		file: existing.map(|_| file),
		origin,
	})
}

fn parsed<T>(text: &str, file: &Path) -> Result<T, ConfigError>
where
	T: DeserializeOwned,
{
	toml::from_str(text).map_err(|error| config_error(&error, text, file))
}

fn read_existing(file: &Path) -> Result<Option<String>, ConfigError> {
	match fs::read_to_string(file) {
		Ok(text) => Ok(Some(text)),
		Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
		Err(error) => Err(ConfigError::Unreadable {
			file: file.to_path_buf(),
			kind: error.kind(),
		}),
	}
}
