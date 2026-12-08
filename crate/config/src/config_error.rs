use std::io;
use std::path::PathBuf;
use std::time::Duration;

use ui::Prose;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigError {
	BadDuration {
		file: PathBuf,
		key: &'static str,
		value: String,
	},
	BadPort {
		file: PathBuf,
		key: &'static str,
		value: i64,
	},
	Empty {
		file: PathBuf,
		key: &'static str,
	},
	Invalid {
		expected: Prose,
		file: PathBuf,
		key: &'static str,
		value: String,
	},
	NoDefault {
		key: &'static str,
		unset_list: Vec<&'static str>,
	},
	NoLocation,
	NotAbsolute {
		file: PathBuf,
		key: &'static str,
		value: String,
	},
	Syntax {
		file: PathBuf,
		line: usize,
	},
	TooLong {
		cap: Duration,
		file: PathBuf,
		key: &'static str,
		value: String,
	},
	TooShort {
		file: PathBuf,
		floor: Duration,
		key: &'static str,
		value: String,
	},
	UnknownKey {
		file: PathBuf,
		key: String,
		line: usize,
	},
	Unreadable {
		file: PathBuf,
		kind: io::ErrorKind,
	},
	WrongType {
		file: PathBuf,
		key: String,
		line: usize,
	},
}
