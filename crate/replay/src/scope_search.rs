use app::{Environment, Exit, RunSetting, RunSettingSource};
use ui::run_dir::{RunScopeName, ScopeFilter};
use ui::{Mode, Stdio, report_warning};

const UNSCOPED: RunScopeName = RunScopeName {
	any_flag: "",
	noun: "",
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScopeSearch {
	filter: ScopeFilter,
	name: RunScopeName,
}

impl ScopeSearch {
	pub(crate) fn filter(&self) -> ScopeFilter {
		self.filter.clone()
	}

	pub(crate) const fn name(&self) -> RunScopeName {
		self.name
	}
}

pub(crate) fn scope_search(
	stdio: &mut Stdio,
	mode: Mode,
	env: &Environment,
	run_setting: &dyn RunSettingSource,
	any_scope: bool,
) -> Result<ScopeSearch, Exit> {
	let name = env.app.scope.unwrap_or(UNSCOPED);
	if any_scope {
		return Ok(ScopeSearch {
			filter: ScopeFilter::Any,
			name,
		});
	}
	let setting = run_setting.run_setting(env);
	if let Some(notice) = setting.warning.as_ref() {
		report_warning(stdio, mode, notice).map_or(Err(Exit::IoError), Ok)?;
	}
	let filter = env
		.app
		.scope
		.map_or(ScopeFilter::Any, |_| scope_filter(&setting));
	Ok(ScopeSearch { filter, name })
}

fn scope_filter(setting: &RunSetting) -> ScopeFilter {
	match (setting.scope.as_ref(), setting.warning.as_ref()) {
		(Some(scope), _) => ScopeFilter::Inside(scope.path.clone()),
		(None, Some(_)) => ScopeFilter::Any,
		(None, None) => ScopeFilter::Outside,
	}
}
