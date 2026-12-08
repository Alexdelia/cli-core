use app::Exit;

use crate::ConfigError;

impl From<&ConfigError> for Exit {
	fn from(_error: &ConfigError) -> Self {
		Self::Config
	}
}
