use std::path::PathBuf;

use app::Environment;
use app::test_support::sandbox::Sandbox;

use crate::ConfigEnv;

fn environment(config_home: Option<&str>, home: Option<&str>) -> Environment {
	let mut env = Sandbox::new().unwrap().env;
	env.config_home = config_home.map(PathBuf::from);
	env.home = home.map(PathBuf::from);
	env
}

#[test]
fn config_env_takes_config_home_and_home() {
	assert_eq!(
		ConfigEnv::from(&environment(Some("/xdg"), Some("/home/a"))),
		ConfigEnv {
			config_home: Some(PathBuf::from("/xdg")),
			home: Some(PathBuf::from("/home/a")),
		}
	);
	assert_eq!(
		ConfigEnv::from(&environment(None, None)),
		ConfigEnv::default()
	);
}
