use std::path::{Path, PathBuf};
use std::time::Duration;

use super::duration;
use crate::ConfigError;

const KEY: &str = "run.age";
const FLOOR: Duration = Duration::from_hours(1);
const CAP: Duration = Duration::from_hours(24);

fn file() -> PathBuf {
	PathBuf::from("/c/config.toml")
}

fn checked(text: &str) -> Result<Duration, ConfigError> {
	duration(Path::new("/c/config.toml"), KEY, text, FLOOR, CAP)
}

#[test]
fn duration_within_bounds_is_kept() {
	assert_eq!(checked("1h"), Ok(FLOOR));
	assert_eq!(checked("1d"), Ok(CAP));
}

#[test]
fn unparsed_duration_is_bad_duration() {
	assert_eq!(
		checked("soon"),
		Err(ConfigError::BadDuration {
			file: file(),
			key: KEY,
			value: "soon".to_owned()
		})
	);
}

#[test]
fn duration_below_floor_carries_the_floor() {
	assert_eq!(
		checked("59m"),
		Err(ConfigError::TooShort {
			file: file(),
			key: KEY,
			value: "59m".to_owned(),
			floor: FLOOR
		})
	);
}

#[test]
fn duration_above_cap_carries_the_cap() {
	assert_eq!(
		checked("25h"),
		Err(ConfigError::TooLong {
			file: file(),
			key: KEY,
			value: "25h".to_owned(),
			cap: CAP
		})
	);
}
