use std::path::PathBuf;

use app::Environment;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConfigEnv {
	pub config_home: Option<PathBuf>,
	pub home: Option<PathBuf>,
}

impl From<&Environment> for ConfigEnv {
	fn from(env: &Environment) -> Self {
		Self {
			config_home: env.config_home.clone(),
			home: env.home.clone(),
		}
	}
}
