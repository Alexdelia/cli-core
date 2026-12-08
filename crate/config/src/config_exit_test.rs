use std::path::PathBuf;

use app::Exit;

use crate::ConfigError;

#[test]
fn config_error_exits_config() {
	for error in [
		ConfigError::NoLocation,
		ConfigError::Syntax {
			file: PathBuf::from("/c/config.toml"),
			line: 1,
		},
	] {
		assert_eq!(Exit::from(&error), Exit::Config);
		assert_eq!(Exit::from(&error).code(), 78_i32);
	}
}
