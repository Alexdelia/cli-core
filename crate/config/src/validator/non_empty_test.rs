use std::path::{Path, PathBuf};

use super::non_empty;
use crate::ConfigError;

const KEY: &str = "greeting.name";

#[test]
fn text_is_kept() {
	assert_eq!(
		non_empty(Path::new("/c/config.toml"), KEY, "you".to_owned()),
		Ok("you".to_owned())
	);
}

#[test]
fn empty_text_is_empty() {
	assert_eq!(
		non_empty(Path::new("/c/config.toml"), KEY, String::new()),
		Err(ConfigError::Empty {
			file: PathBuf::from("/c/config.toml"),
			key: KEY
		})
	);
}
