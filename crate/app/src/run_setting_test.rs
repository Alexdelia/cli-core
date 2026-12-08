use crate::test_support::sandbox::Sandbox;
use crate::{DefaultRunSetting, RunSetting, RunSettingSource as _};

#[test]
fn default_run_setting_is_the_default() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		DefaultRunSetting.run_setting(&sandbox.env),
		RunSetting::DEFAULT
	);
}
