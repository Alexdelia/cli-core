use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use app::test_support::demo_app::DEMO;
use serde::Deserialize;

use super::load;
use crate::test_support::demo_schema::DemoSchema;
use crate::test_support::sandbox::Sandbox;
use crate::{ConfigEnv, ConfigError, Loaded, Origin, Schema};

const DAY: u64 = 86_400;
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

fn loaded(sandbox: &Sandbox) -> Loaded<DemoSchema> {
	load::<DemoSchema>(DEMO, &sandbox.env, &()).unwrap()
}

fn failure(sandbox: &Sandbox, text: &str) -> ConfigError {
	sandbox.write(text).unwrap();
	load::<DemoSchema>(DEMO, &sandbox.env, &()).unwrap_err()
}

#[test]
fn missing_file_gives_defaults() {
	let sandbox = Sandbox::new().unwrap();
	let loaded = loaded(&sandbox);
	assert_eq!(loaded.file, None);
	assert_eq!(loaded.config, DemoSchema::default());
	assert_eq!(loaded.config.name, "world");
	assert_eq!(loaded.config.age, Duration::from_secs(DAY));
	assert_eq!(
		loaded.origin,
		[
			("greeting.name", Origin::Default),
			("run.age", Origin::Default)
		]
	);
}

#[test]
fn file_overrides_one_key_and_reports_origin() {
	let sandbox = Sandbox::new().unwrap();
	sandbox.write("[run]\nage = \"2d\"\n").unwrap();
	let loaded = loaded(&sandbox);
	assert_eq!(loaded.file, Some(sandbox.file));
	assert_eq!(loaded.config.age, Duration::from_secs(2 * DAY));
	assert_eq!(loaded.config.name, "world");
}

#[test]
fn origin_is_file_only_for_present_keys() {
	let sandbox = Sandbox::new().unwrap();
	sandbox
		.write("[greeting]\nname = \"you\"\n[run]\n")
		.unwrap();
	assert_eq!(
		loaded(&sandbox).origin,
		[
			("greeting.name", Origin::File),
			("run.age", Origin::Default)
		]
	);
}

#[test]
fn file_sets_every_key() {
	let sandbox = Sandbox::new().unwrap();
	sandbox
		.write("[greeting]\nname = \"you\"\n[run]\nage = \"90m\"\n")
		.unwrap();
	let loaded = loaded(&sandbox);
	assert_eq!(loaded.config.name, "you");
	assert_eq!(loaded.config.age, Duration::from_mins(90));
	assert!(
		loaded
			.origin
			.iter()
			.all(|&(_, origin)| origin == Origin::File)
	);
}

#[test]
fn empty_file_gives_defaults_from_the_file() {
	let sandbox = Sandbox::new().unwrap();
	sandbox.write("").unwrap();
	let loaded = loaded(&sandbox);
	assert_eq!(loaded.file, Some(sandbox.file));
	assert_eq!(loaded.config, DemoSchema::default());
}

#[test]
fn unknown_key_names_key_and_line() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[run]\nagee = \"1d\"\n"),
		ConfigError::UnknownKey {
			file: sandbox.file.clone(),
			line: 2,
			key: "agee".to_owned()
		}
	);
}

#[test]
fn unknown_section_names_it() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[nope]\n"),
		ConfigError::UnknownKey {
			file: sandbox.file.clone(),
			line: 1,
			key: "nope".to_owned()
		}
	);
}

#[test]
fn wrong_type_names_key_and_line() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[greeting]\nname = \"you\"\n[run]\nage = 7\n"),
		ConfigError::WrongType {
			file: sandbox.file.clone(),
			line: 4,
			key: "age".to_owned()
		}
	);
}

#[test]
fn wrong_type_in_an_inline_table_names_the_inner_key() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "greeting = { name = 7 }\n"),
		ConfigError::WrongType {
			file: sandbox.file.clone(),
			line: 1,
			key: "name".to_owned()
		}
	);
}

#[test]
fn syntax_error_has_its_line() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[run]\n\nage = = 1\n"),
		ConfigError::Syntax {
			file: sandbox.file.clone(),
			line: 3
		}
	);
}

#[test]
fn bad_duration_names_the_key() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[run]\nage = \"1w\"\n"),
		ConfigError::BadDuration {
			file: sandbox.file.clone(),
			key: "run.age",
			value: "1w".to_owned()
		}
	);
}

#[test]
fn duration_above_the_cap_is_rejected() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[run]\nage = \"3651d\"\n"),
		ConfigError::TooLong {
			file: sandbox.file.clone(),
			key: "run.age",
			value: "3651d".to_owned(),
			cap: Duration::from_secs(3650 * DAY)
		}
	);
	sandbox.write("[run]\nage = \"3650d\"\n").unwrap();
	assert_eq!(loaded(&sandbox).config.age, Duration::from_secs(3650 * DAY));
}

#[test]
fn duration_below_the_floor_is_rejected() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[run]\nage = \"59m\"\n"),
		ConfigError::TooShort {
			file: sandbox.file.clone(),
			key: "run.age",
			value: "59m".to_owned(),
			floor: Duration::from_hours(1)
		}
	);
	for value in ["1h", "60m", "3600s"] {
		sandbox
			.write(&format!("[run]\nage = \"{value}\"\n"))
			.unwrap();
		assert_eq!(
			loaded(&sandbox).config.age,
			Duration::from_hours(1),
			"{value}"
		);
	}
}

#[test]
fn empty_name_is_rejected() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		failure(&sandbox, "[greeting]\nname = \"\"\n"),
		ConfigError::Empty {
			file: sandbox.file.clone(),
			key: "greeting.name"
		}
	);
}

#[test]
fn unreadable_file_is_unreadable() {
	let sandbox = Sandbox::new().unwrap();
	fs::create_dir_all(&sandbox.file).unwrap();
	assert_eq!(
		loaded_error(&sandbox.env),
		ConfigError::Unreadable {
			file: sandbox.file.clone(),
			kind: io::ErrorKind::IsADirectory
		}
	);
}

fn loaded_error(env: &ConfigEnv) -> ConfigError {
	load::<DemoSchema>(DEMO, env, &()).unwrap_err()
}

#[test]
fn no_home_and_no_xdg_is_no_location() {
	assert_eq!(loaded_error(&ConfigEnv::default()), ConfigError::NoLocation);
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
