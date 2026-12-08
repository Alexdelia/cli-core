use std::time::Duration;

use app::{RunSetting, RunSettingSource as _};
use cli_core::config::{ConfigError, warning};
use config::test_support::located_sandbox::{config_file, located_sandbox, write_config};

use crate::demo_run_setting::DemoRunSetting;

#[test]
fn demo_run_setting_warns_on_a_broken_config() {
	let sandbox = located_sandbox().unwrap();
	write_config(&sandbox, "[run]\nage = = 1\n").unwrap();
	assert_eq!(
		DemoRunSetting.run_setting(&sandbox.env),
		RunSetting {
			warning: Some(warning(&ConfigError::Syntax {
				file: config_file(&sandbox),
				line: 2
			})),
			..RunSetting::DEFAULT
		}
	);
}

#[test]
fn demo_run_setting_keeps_runs_for_the_configured_age() {
	let sandbox = located_sandbox().unwrap();
	write_config(&sandbox, "[run]\nage = \"2d\"\n").unwrap();
	assert_eq!(
		DemoRunSetting.run_setting(&sandbox.env),
		RunSetting {
			retention: Duration::from_hours(48),
			..RunSetting::DEFAULT
		}
	);
}
