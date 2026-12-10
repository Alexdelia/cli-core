use app::test_support::sandbox::Sandbox;
use app::{Exit, RunSetting};
use ui::Notice;
use ui::run_dir::ScopeFilter;
use ui::test_support::captured::failing;
use ui::test_support::captured_on::captured_on;
use ui::test_support::preset_mode::PLAIN;
use ui::{Terminal, prose};

use crate::scope_search::{ScopeSearch, scope_search};
use crate::test_support::scoped_app::{FIRST, WORKSPACE, inside, scoped};

fn searched(sandbox: &Sandbox, any_scope: bool) -> (Result<ScopeSearch, Exit>, String) {
	let mut captured = captured_on(Terminal::default());
	let search = scope_search(
		&mut captured.stdio,
		PLAIN,
		&sandbox.env,
		&sandbox.run_setting,
		any_scope,
	);
	(search, captured.err.text().unwrap())
}

fn broken() -> RunSetting {
	RunSetting {
		warning: Some(Notice::from(prose!("broken config"))),
		..RunSetting::DEFAULT
	}
}

#[test]
fn app_without_scope_searches_every_scope() {
	let sandbox = Sandbox::new().unwrap().with_run_setting(inside(FIRST));
	let (search, err) = searched(&sandbox, false);
	assert_eq!(search.unwrap().filter(), ScopeFilter::Any);
	assert_eq!(err, "");
}

#[test]
fn scoped_app_filters_from_its_run_setting() {
	let sandbox = scoped(Sandbox::new().unwrap(), inside(FIRST));
	let search = searched(&sandbox, false).0.unwrap();
	assert_eq!(search.filter(), ScopeFilter::Inside(FIRST.to_owned()));
	assert_eq!(search.name(), WORKSPACE);
	assert_eq!(
		searched(&sandbox, true).0.unwrap().filter(),
		ScopeFilter::Any
	);
}

#[test]
fn scoped_app_shows_the_run_setting_warning() {
	let sandbox = scoped(Sandbox::new().unwrap(), broken());
	let (search, err) = searched(&sandbox, false);
	assert_eq!(search.unwrap().filter(), ScopeFilter::Any);
	assert_eq!(err, "warning: broken config\n");
}

#[test]
fn app_without_scope_shows_the_run_setting_warning() {
	let sandbox = Sandbox::new().unwrap().with_run_setting(broken());
	let (search, err) = searched(&sandbox, false);
	assert_eq!(search.unwrap().filter(), ScopeFilter::Any);
	assert_eq!(err, "warning: broken config\n");
}

#[test]
fn any_scope_does_not_read_the_run_setting() {
	let sandbox = scoped(Sandbox::new().unwrap(), broken());
	let (searched_any, err) = searched(&sandbox, true);
	let search = searched_any.unwrap();
	assert_eq!(search.filter(), ScopeFilter::Any);
	assert_eq!(search.name(), WORKSPACE);
	assert_eq!(err, "");
}

#[test]
fn unwritable_warning_is_io_error() {
	let sandbox = Sandbox::new().unwrap().with_run_setting(broken());
	let mut stdio = failing(None, Some(0));
	let search = scope_search(&mut stdio, PLAIN, &sandbox.env, &sandbox.run_setting, false);
	assert_eq!(search.err(), Some(Exit::IoError));
}

#[test]
fn scoped_app_keeps_its_scope_beside_a_warning() {
	let warned_inside = RunSetting {
		scope: inside(FIRST).scope,
		..broken()
	};
	let sandbox = scoped(Sandbox::new().unwrap(), warned_inside);
	let (search, err) = searched(&sandbox, false);
	assert_eq!(
		search.unwrap().filter(),
		ScopeFilter::Inside(FIRST.to_owned())
	);
	assert_eq!(err, "warning: broken config\n");
}

#[test]
fn scoped_app_outside_any_scope_searches_outside() {
	let sandbox = scoped(Sandbox::new().unwrap(), RunSetting::DEFAULT);
	let (search, err) = searched(&sandbox, false);
	assert_eq!(search.unwrap().filter(), ScopeFilter::Outside);
	assert_eq!(err, "");
}
