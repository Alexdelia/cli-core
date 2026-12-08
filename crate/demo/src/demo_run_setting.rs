use app::{Environment, RunSetting, RunSettingSource};
use cli_core::config::{ConfigEnv, load, warning};

use crate::demo_schema::DemoSchema;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DemoRunSetting;

impl RunSettingSource for DemoRunSetting {
	fn run_setting(&self, env: &Environment) -> RunSetting {
		load::<DemoSchema>(env.app, &ConfigEnv::from(env), &()).map_or_else(
			|error| RunSetting {
				warning: Some(warning(&error)),
				..RunSetting::DEFAULT
			},
			|loaded| RunSetting {
				retention: loaded.config.age(),
				..RunSetting::DEFAULT
			},
		)
	}
}
