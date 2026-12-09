use app::test_support::demo_app::DEMO;
use app::test_support::sandbox::Sandbox;
use app::{AppId, RunSetting};
use ui::RunScope;
use ui::run_dir::RunScopeName;

pub(crate) const WORKSPACE: RunScopeName = RunScopeName {
	any_flag: "--any-workspace",
	noun: "workspace",
};

pub(crate) const SCOPED_DEMO: AppId = AppId {
	scope: Some(WORKSPACE),
	..DEMO
};

pub(crate) const FIRST: &str = "/srv/first";
pub(crate) const SECOND: &str = "/srv/second";

pub(crate) fn inside(path: &str) -> RunSetting {
	RunSetting {
		scope: Some(RunScope {
			label: "scope".to_owned(),
			path: path.to_owned(),
		}),
		..RunSetting::DEFAULT
	}
}

pub(crate) fn scoped(sandbox: Sandbox, run_setting: RunSetting) -> Sandbox {
	let mut scoped = sandbox.with_run_setting(run_setting);
	scoped.env.app = SCOPED_DEMO;
	scoped
}
