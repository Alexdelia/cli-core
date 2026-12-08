use std::path::{Path, PathBuf};

use app::test_support::demo_app::DEMO;

use super::file_path;
use crate::ConfigEnv;

fn env(config_home: Option<&str>, home: Option<&str>) -> ConfigEnv {
	ConfigEnv {
		config_home: config_home.map(PathBuf::from),
		home: home.map(PathBuf::from),
	}
}

#[test]
fn path_uses_app_name_under_xdg() {
	assert_eq!(
		file_path(DEMO, &env(Some("/xdg"), Some("/home/a"))).as_deref(),
		Some(Path::new("/xdg/demo/config.toml"))
	);
}

#[test]
fn path_falls_back_to_home_config() {
	assert_eq!(
		file_path(DEMO, &env(None, Some("/home/a"))).as_deref(),
		Some(Path::new("/home/a/.config/demo/config.toml"))
	);
}

#[test]
fn no_path_without_either() {
	assert_eq!(file_path(DEMO, &env(None, None)), None);
}
