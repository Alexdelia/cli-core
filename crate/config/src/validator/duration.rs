use std::path::Path;
use std::time::Duration;

use crate::{ConfigError, parse_duration};

pub fn duration(
	source_file: &Path,
	key: &'static str,
	text: &str,
	floor: Duration,
	cap: Duration,
) -> Result<Duration, ConfigError> {
	let file = source_file.to_path_buf();
	let value = text.to_owned();
	match parse_duration(text) {
		None => Err(ConfigError::BadDuration { file, key, value }),
		Some(parsed) if parsed > cap => Err(ConfigError::TooLong {
			cap,
			file,
			key,
			value,
		}),
		Some(parsed) if parsed < floor => Err(ConfigError::TooShort {
			file,
			floor,
			key,
			value,
		}),
		Some(parsed) => Ok(parsed),
	}
}
