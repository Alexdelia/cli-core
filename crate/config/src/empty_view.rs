use app::AppId;

use crate::{ConfigEnv, ConfigError, ConfigView};

#[derive(Clone, Copy, Debug, Default)]
pub struct EmptyView;

impl ConfigView for EmptyView {
	fn show(&self, _app: AppId, _env: &ConfigEnv) -> Result<String, ConfigError> {
		Ok(String::new())
	}

	fn template(&self) -> String {
		String::new()
	}
}
