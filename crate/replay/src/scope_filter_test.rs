use app::RunSetting;
use ui::Notice;
use ui::run_dir::ScopeFilter;

use crate::scope_filter;
use crate::test_support::scoped_app::{FIRST, inside};

fn warned(run_setting: RunSetting) -> RunSetting {
	RunSetting {
		warning: Some(Notice::from(ui::prose!("broken config"))),
		..run_setting
	}
}

#[test]
fn scope_from_run_setting_is_inside() {
	assert_eq!(
		scope_filter(&inside(FIRST), false),
		ScopeFilter::Inside(FIRST.to_owned())
	);
	assert_eq!(
		scope_filter(&warned(inside(FIRST)), false),
		ScopeFilter::Inside(FIRST.to_owned())
	);
}

#[test]
fn warning_without_scope_searches_every_scope() {
	assert_eq!(
		scope_filter(&warned(RunSetting::DEFAULT), false),
		ScopeFilter::Any
	);
}

#[test]
fn no_scope_and_no_warning_is_outside() {
	assert_eq!(
		scope_filter(&RunSetting::DEFAULT, false),
		ScopeFilter::Outside
	);
}

#[test]
fn any_scope_searches_every_scope() {
	assert_eq!(scope_filter(&inside(FIRST), true), ScopeFilter::Any);
	assert_eq!(scope_filter(&RunSetting::DEFAULT, true), ScopeFilter::Any);
}
