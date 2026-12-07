use std::time::Duration;

use ui::run_dir::DEFAULT_RETENTION;
use ui::{Notice, RunScope};

use crate::Environment;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSetting {
	pub retention: Duration,
	pub scope: Option<RunScope>,
	pub warning: Option<Notice>,
}

impl RunSetting {
	pub const DEFAULT: Self = Self {
		retention: DEFAULT_RETENTION,
		scope: None,
		warning: None,
	};
}

pub trait RunSettingSource {
	fn run_setting(&self, env: &Environment) -> RunSetting;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct DefaultRunSetting;

impl RunSettingSource for DefaultRunSetting {
	fn run_setting(&self, _env: &Environment) -> RunSetting {
		RunSetting::DEFAULT
	}
}
