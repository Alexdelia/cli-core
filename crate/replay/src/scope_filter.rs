use app::RunSetting;
use ui::run_dir::ScopeFilter;

#[must_use]
pub fn scope_filter(setting: &RunSetting, any_scope: bool) -> ScopeFilter {
	if any_scope {
		return ScopeFilter::Any;
	}
	match (setting.scope.as_ref(), setting.warning.as_ref()) {
		(Some(scope), _) => ScopeFilter::Inside(scope.path.clone()),
		(None, Some(_)) => ScopeFilter::Any,
		(None, None) => ScopeFilter::Outside,
	}
}
