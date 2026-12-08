use std::io;
use std::path::Path;
use std::time::Duration;

use ui::resource::{config as config_resource, env_unset, io_error, number, path};
use ui::{Fragment, Notice, Prose, prose};

use crate::{ConfigError, format_duration};

const CONFIG_HOME_VARIABLE: &str = "XDG_CONFIG_HOME";
const HOME_VARIABLE: &str = "HOME";
const SHOWN_UNSET_COUNT: usize = 2;

#[must_use]
pub fn config_help(error: &ConfigError) -> Option<Prose> {
	warning(error).help
}

#[must_use]
pub fn config_prose(error: &ConfigError) -> Prose {
	warning(error).prose
}

#[must_use]
pub fn warning(error: &ConfigError) -> Notice {
	match error.clone() {
		ConfigError::BadDuration { file, key, value } => helped(
			key_is_value(&file, key, &value),
			prose!("write a count and a unit among d, h, m, s like 7d"),
		),
		ConfigError::BadPort { file, key, value } => helped(
			key_is_value(&file, key, &value.to_string()),
			prose!("write a port from 1 to 65535"),
		),
		ConfigError::Empty { file, key } => empty(&file, key).into(),
		ConfigError::Invalid {
			expected,
			file,
			key,
			value,
		} => helped(key_is_value(&file, key, &value), expected),
		ConfigError::NoDefault { key, unset_list } => helped(
			no_default(key, &unset_list),
			prose!("set the key in the config file"),
		),
		ConfigError::NoLocation => no_location().into(),
		ConfigError::NotAbsolute { file, key, value } => helped(
			key_is_value(&file, key, &value),
			prose!("write an absolute path"),
		),
		ConfigError::Syntax { file, line } => syntax(&file, line).into(),
		ConfigError::TooLong {
			cap,
			file,
			key,
			value,
		} => too_long(&file, key, &value, cap).into(),
		ConfigError::TooShort {
			file,
			floor,
			key,
			value,
		} => too_short(&file, key, &value, floor).into(),
		ConfigError::UnknownKey { file, key, line } => unknown_key(&file, &key, line).into(),
		ConfigError::Unreadable { file, kind } => unreadable(&file, kind).into(),
		ConfigError::WrongType { file, key, line } => wrong_type(&file, &key, line).into(),
	}
}

fn count_of(value: usize) -> Fragment {
	number(u64::try_from(value).unwrap_or(u64::MAX))
}

fn empty(file: &Path, key: &str) -> Prose {
	prose!(
		"{}: {} is empty",
		path::file(file),
		config_resource::key(key)
	)
}

const fn helped(prose: Prose, help: Prose) -> Notice {
	Notice {
		help: Some(help),
		prose,
	}
}
fn key_is_value(file: &Path, key: &str, value: &str) -> Prose {
	prose!(
		"{}: {} is {}",
		path::file(file),
		config_resource::key(key),
		config_resource::source(value)
	)
}

fn no_default(key: &str, unset_list: &[&str]) -> Prose {
	let key_fragment = config_resource::key(key);
	match *unset_list {
		[] => prose!("{} has no default", key_fragment),
		[only] => prose!("{} has no default: {}", key_fragment, env_unset(only)),
		[first, second] => prose!(
			"{} has no default: {} and {}",
			key_fragment,
			env_unset(first),
			env_unset(second)
		),
		[first, second, ..] => prose!(
			"{} has no default: {}, {} and {} more unset",
			key_fragment,
			env_unset(first),
			env_unset(second),
			count_of(unset_list.len().saturating_sub(SHOWN_UNSET_COUNT))
		),
	}
}

fn no_location() -> Prose {
	prose!(
		"no config location: {} and {}",
		env_unset(CONFIG_HOME_VARIABLE),
		env_unset(HOME_VARIABLE)
	)
}

fn syntax(file: &Path, line: usize) -> Prose {
	prose!(
		"{} line {} is not valid toml",
		path::file(file),
		count_of(line)
	)
}

fn too_long(file: &Path, key: &str, value: &str, cap: Duration) -> Prose {
	prose!(
		"{}: {} is {}, longer than {}",
		path::file(file),
		config_resource::key(key),
		config_resource::source(value),
		config_resource::source(&format_duration(cap))
	)
}

fn too_short(file: &Path, key: &str, value: &str, floor: Duration) -> Prose {
	prose!(
		"{}: {} is {}, shorter than {}",
		path::file(file),
		config_resource::key(key),
		config_resource::source(value),
		config_resource::source(&format_duration(floor))
	)
}

fn unknown_key(file: &Path, key: &str, line: usize) -> Prose {
	prose!(
		"{} line {}: unknown key {}",
		path::file(file),
		count_of(line),
		config_resource::key(key)
	)
}

fn unreadable(file: &Path, kind: io::ErrorKind) -> Prose {
	prose!(
		"cannot read {}: {}",
		path::file(file),
		io_error(&io::Error::from(kind))
	)
}

fn wrong_type(file: &Path, key: &str, line: usize) -> Prose {
	prose!(
		"{} line {}: {} has the wrong type",
		path::file(file),
		count_of(line),
		config_resource::key(key)
	)
}
