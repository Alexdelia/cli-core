use crate::{Environment, RunSetting, RunSettingSource};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixedRunSetting(pub RunSetting);

impl RunSettingSource for FixedRunSetting {
	fn run_setting(&self, _env: &Environment) -> RunSetting {
		self.0.clone()
	}
}
