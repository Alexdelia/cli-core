use std::path::Path;

use crate::ConfigError;

pub fn non_empty(file: &Path, key: &'static str, value: String) -> Result<String, ConfigError> {
	if value.is_empty() {
		Err(ConfigError::Empty {
			file: file.to_path_buf(),
			key,
		})
	} else {
		Ok(value)
	}
}
