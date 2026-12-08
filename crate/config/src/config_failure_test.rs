use std::io;
use std::path::PathBuf;
use std::time::Duration;

use ui::resource::{self, config as config_resource, io_error, number, path};
use ui::{Notice, prose};

use super::{config_help, config_prose, warning};
use crate::ConfigError;

fn file() -> PathBuf {
	PathBuf::from("/c/config.toml")
}

#[test]
fn no_location_names_both_variables() {
	let error = ConfigError::NoLocation;
	assert_eq!(
		config_prose(&error),
		prose!(
			"no config location: {} and {}",
			resource::env_unset("XDG_CONFIG_HOME"),
			resource::env_unset("HOME")
		)
	);
	assert_eq!(config_help(&error), None);
}

#[test]
fn unreadable_names_file_and_io_error() {
	let error = ConfigError::Unreadable {
		file: file(),
		kind: io::ErrorKind::IsADirectory,
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"cannot read {}: {}",
			path::file(&file()),
			io_error(&io::Error::from(io::ErrorKind::IsADirectory))
		)
	);
}

#[test]
fn syntax_error_names_its_line() {
	let error = ConfigError::Syntax {
		file: file(),
		line: 3,
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"{} line {} is not valid toml",
			path::file(&file()),
			number(3)
		)
	);
}

#[test]
fn unknown_key_names_key_and_line() {
	let error = ConfigError::UnknownKey {
		file: file(),
		line: 2,
		key: "agee".to_owned(),
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"{} line {}: unknown key {}",
			path::file(&file()),
			number(2),
			config_resource::key("agee")
		)
	);
}

#[test]
fn wrong_type_names_key_and_line() {
	let error = ConfigError::WrongType {
		file: file(),
		line: 4,
		key: "age".to_owned(),
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"{} line {}: {} has the wrong type",
			path::file(&file()),
			number(4),
			config_resource::key("age")
		)
	);
}

fn key_is_value(key: &str, value: &str) -> ui::Prose {
	prose!(
		"{}: {} is {}",
		path::file(&file()),
		config_resource::key(key),
		config_resource::source(value)
	)
}

#[test]
fn bad_duration_helps_with_the_format() {
	let error = ConfigError::BadDuration {
		file: file(),
		key: "run.age",
		value: "7".to_owned(),
	};
	assert_eq!(config_prose(&error), key_is_value("run.age", "7"));
	assert_eq!(
		config_help(&error),
		Some(prose!("write a count and a unit among d, h, m, s like 7d"))
	);
}

#[test]
fn duration_below_floor_names_key_and_floor() {
	let error = ConfigError::TooShort {
		file: file(),
		key: "run.age",
		value: "59m".to_owned(),
		floor: Duration::from_hours(1),
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"{}: {} is {}, shorter than {}",
			path::file(&file()),
			config_resource::key("run.age"),
			config_resource::source("59m"),
			config_resource::source("1h")
		)
	);
	assert_eq!(config_help(&error), None);
}

#[test]
fn duration_above_cap_names_key_and_cap() {
	let error = ConfigError::TooLong {
		file: file(),
		key: "run.age",
		value: "3651d".to_owned(),
		cap: Duration::from_hours(3650 * 24),
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"{}: {} is {}, longer than {}",
			path::file(&file()),
			config_resource::key("run.age"),
			config_resource::source("3651d"),
			config_resource::source("3650d")
		)
	);
	assert_eq!(config_help(&error), None);
}

#[test]
fn bad_port_names_its_key_and_the_bounds() {
	let error = ConfigError::BadPort {
		file: file(),
		key: "serve.port",
		value: 70_000,
	};
	assert_eq!(config_prose(&error), key_is_value("serve.port", "70000"));
	assert_eq!(
		config_help(&error),
		Some(prose!("write a port from 1 to 65535"))
	);
}

#[test]
fn relative_path_helps_with_an_absolute_one() {
	let error = ConfigError::NotAbsolute {
		file: file(),
		key: "store.dir",
		value: "store".to_owned(),
	};
	assert_eq!(config_prose(&error), key_is_value("store.dir", "store"));
	assert_eq!(config_help(&error), Some(prose!("write an absolute path")));
}

#[test]
fn empty_names_its_key() {
	let error = ConfigError::Empty {
		file: file(),
		key: "greeting.name",
	};
	assert_eq!(
		config_prose(&error),
		prose!(
			"{}: {} is empty",
			path::file(&file()),
			config_resource::key("greeting.name")
		)
	);
	assert_eq!(config_help(&error), None);
}

fn no_default(unset_list: Vec<&'static str>) -> ConfigError {
	ConfigError::NoDefault {
		key: "store.dir",
		unset_list,
	}
}

#[test]
fn no_default_names_each_unset_variable() {
	let key = || config_resource::key("store.dir");
	assert_eq!(
		config_prose(&no_default(Vec::new())),
		prose!("{} has no default", key())
	);
	assert_eq!(
		config_prose(&no_default(vec!["HOME"])),
		prose!("{} has no default: {}", key(), resource::env_unset("HOME"))
	);
	assert_eq!(
		config_prose(&no_default(vec!["DEMO_HOME", "HOME"])),
		prose!(
			"{} has no default: {} and {}",
			key(),
			resource::env_unset("DEMO_HOME"),
			resource::env_unset("HOME")
		)
	);
	assert_eq!(
		config_prose(&no_default(vec!["A", "B", "C", "D"])),
		prose!(
			"{} has no default: {}, {} and {} more unset",
			key(),
			resource::env_unset("A"),
			resource::env_unset("B"),
			number(2)
		)
	);
	assert_eq!(
		config_help(&no_default(Vec::new())),
		Some(prose!("set the key in the config file"))
	);
}

#[test]
fn invalid_carries_its_expected_prose() {
	let expected = prose!(
		"write {} like 3000-4000",
		config_resource::source("start-end")
	);
	let error = ConfigError::Invalid {
		file: file(),
		key: "port.range",
		value: "9-1".to_owned(),
		expected: expected.clone(),
	};
	assert_eq!(config_prose(&error), key_is_value("port.range", "9-1"));
	assert_eq!(config_help(&error), Some(expected));
}

#[test]
fn warning_carries_prose_and_help() {
	let error = ConfigError::NotAbsolute {
		file: file(),
		key: "store.dir",
		value: "store".to_owned(),
	};
	assert_eq!(
		warning(&error),
		Notice {
			help: Some(prose!("write an absolute path")),
			prose: key_is_value("store.dir", "store"),
		}
	);
}
