use std::path::Path;

use crate::ConfigError;

pub fn port(file: &Path, key: &'static str, value: i64) -> Result<u16, ConfigError> {
	u16::try_from(value)
		.ok()
		.filter(|port| *port != 0)
		.ok_or_else(|| ConfigError::BadPort {
			file: file.to_path_buf(),
			key,
			value,
		})
}
