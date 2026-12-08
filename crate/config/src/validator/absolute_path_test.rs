use std::path::{Path, PathBuf};

use super::absolute_path;
use crate::ConfigError;

const KEY: &str = "store.dir";

#[test]
fn absolute_path_is_kept() {
	assert_eq!(
		absolute_path(Path::new("/c/config.toml"), KEY, PathBuf::from("/store")),
		Ok(PathBuf::from("/store"))
	);
}

#[test]
fn relative_or_empty_path_is_not_absolute() {
	for value in ["", "store", "~/x", "./store"] {
		assert_eq!(
			absolute_path(Path::new("/c/config.toml"), KEY, PathBuf::from(value)),
			Err(ConfigError::NotAbsolute {
				file: PathBuf::from("/c/config.toml"),
				key: KEY,
				value: value.to_owned()
			}),
			"{value:?}"
		);
	}
}
