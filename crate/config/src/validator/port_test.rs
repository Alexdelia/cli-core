use std::path::{Path, PathBuf};

use super::port;
use crate::ConfigError;

const KEY: &str = "serve.port";

#[test]
fn port_from_one_to_the_top_is_kept() {
	for value in [1, 4_100, 0xFFFF] {
		assert_eq!(
			port(Path::new("/c/config.toml"), KEY, value).map(i64::from),
			Ok(value)
		);
	}
}

#[test]
fn port_out_of_range_is_bad_port() {
	for value in [0, 0x1_0000, 70_000, -1] {
		assert_eq!(
			port(Path::new("/c/config.toml"), KEY, value),
			Err(ConfigError::BadPort {
				file: PathBuf::from("/c/config.toml"),
				key: KEY,
				value
			}),
			"{value}"
		);
	}
}
