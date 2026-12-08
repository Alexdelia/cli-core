use std::path::{Path, PathBuf};

use crate::ConfigError;

pub fn absolute_path(
	file: &Path,
	key: &'static str,
	value: PathBuf,
) -> Result<PathBuf, ConfigError> {
	if value.is_absolute() {
		Ok(value)
	} else {
		Err(ConfigError::NotAbsolute {
			file: file.to_path_buf(),
			key,
			value: value.to_string_lossy().into_owned(),
		})
	}
}
