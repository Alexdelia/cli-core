use super::load;
use crate::test_support::sandbox::Sandbox;
use crate::{ConfigError, Origin, Schema};
use app::test_support::demo_app::DEMO;
use serde::Deserialize;
use std::path::{Path, PathBuf};

const STORE_KEY: &str = "store.dir";

#[derive(Debug, PartialEq, Eq)]
struct StoreSchema {
	dir: PathBuf,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawStore {
	store: RawStoreSection,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawStoreSection {
	dir: Option<PathBuf>,
}

impl Schema for StoreSchema {
	type Env = Option<PathBuf>;
	type Raw = RawStore;

	fn default_entry_list(_env: &Option<PathBuf>) -> Vec<(&'static str, toml::Value)> {
		Vec::new()
	}

	fn entry_list(&self) -> Vec<(&'static str, toml::Value)> {
		vec![(
			STORE_KEY,
			toml::Value::String(self.dir.to_string_lossy().into_owned()),
		)]
	}

	fn resolve(raw: RawStore, _file: &Path, env: &Option<PathBuf>) -> Result<Self, ConfigError> {
		raw.store
			.dir
			.or_else(|| env.clone())
			.map(|dir| Self { dir })
			.ok_or_else(|| ConfigError::NoDefault {
				key: STORE_KEY,
				unset_list: vec!["DEMO_HOME", "HOME"],
			})
	}
}

#[test]
fn schema_env_reaches_resolve() {
	let sandbox = Sandbox::new().unwrap();
	let from_env = load::<StoreSchema>(DEMO, &sandbox.env, &Some(PathBuf::from("/env")))
		.unwrap()
		.config;
	assert_eq!(from_env.dir, Path::new("/env"));
	assert_eq!(
		load::<StoreSchema>(DEMO, &sandbox.env, &None).unwrap_err(),
		ConfigError::NoDefault {
			key: STORE_KEY,
			unset_list: vec!["DEMO_HOME", "HOME"]
		}
	);
}

#[test]
fn key_in_file_needs_no_schema_env() {
	let sandbox = Sandbox::new().unwrap();
	sandbox.write("[store]\ndir = \"/file\"\n").unwrap();
	let loaded = load::<StoreSchema>(DEMO, &sandbox.env, &None).unwrap();
	assert_eq!(loaded.config.dir, Path::new("/file"));
	assert_eq!(loaded.origin, [(STORE_KEY, Origin::File)]);
	assert_eq!(StoreSchema::default_entry_list(&None), []);
}
