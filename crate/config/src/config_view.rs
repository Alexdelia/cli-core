use app::AppId;

use crate::{ConfigEnv, ConfigError};

pub trait ConfigView {
	fn show(&self, app: AppId, env: &ConfigEnv) -> Result<String, ConfigError>;

	fn template(&self) -> String;
}
