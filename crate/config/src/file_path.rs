use std::path::PathBuf;

use app::AppId;

use crate::ConfigEnv;

const FILE_NAME: &str = "config.toml";
const DEFAULT_CONFIG_DIR: &str = ".config";

#[must_use]
pub fn file_path(app: AppId, env: &ConfigEnv) -> Option<PathBuf> {
	env.config_home
		.clone()
		.or_else(|| env.home.as_ref().map(|home| home.join(DEFAULT_CONFIG_DIR)))
		.map(|dir| dir.join(app.name).join(FILE_NAME))
}
