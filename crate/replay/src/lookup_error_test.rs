use std::io;
use std::path::PathBuf;

use app::Exit;
use ui::Terminal;
use ui::run_dir::{ResolveError, RunScopeName, ScopeFilter};
use ui::test_support::captured::failing;
use ui::test_support::captured_on::captured_on;
use ui::test_support::preset_mode::PLAIN;

use crate::LookupError;
use crate::test_support::scoped_app::WORKSPACE;

const WORKTREE: RunScopeName = RunScopeName {
	any_flag: "--any-worktree",
	noun: "worktree",
};

fn failed(error: &LookupError) -> (Exit, String) {
	let mut captured = captured_on(Terminal::default());
	let exit = error.fail(&mut captured.stdio, PLAIN);
	(exit, captured.err.text().unwrap())
}

#[test]
fn run_with_any_scope_names_the_flag() {
	let error = LookupError::RunWithAnyScope {
		run: "latest".to_owned(),
		scope_name: WORKTREE,
	};
	assert_eq!(
		failed(&error),
		(
			Exit::Usage,
			"error: --any-worktree takes a tool name, not run latest\n".to_owned()
		)
	);
}

#[test]
fn run_with_list_is_usage_error() {
	let error = LookupError::RunWithList {
		run: "2026".to_owned(),
	};
	assert_eq!(
		failed(&error),
		(
			Exit::Usage,
			"error: --list takes a tool name, not run 2026\n".to_owned()
		)
	);
}

#[test]
fn stopped_picker_is_io_error() {
	let error = LookupError::Picker(io::ErrorKind::BrokenPipe);
	let (exit, err) = failed(&error);
	assert_eq!(exit, Exit::IoError);
	assert!(err.starts_with("error: the picker stopped: "), "{err}");
}

#[test]
fn resolve_error_keeps_its_prose_help_and_exit() {
	let error = LookupError::Resolve(ResolveError::NoMatch {
		process: None,
		root: PathBuf::from("/runs"),
		scope: ScopeFilter::Outside,
		scope_name: WORKSPACE,
	});
	assert_eq!(
		failed(&error),
		(
			Exit::Unavailable,
			"error: no matching run outside any workspace\nhelp: --any-workspace searches every workspace\n"
				.to_owned()
		)
	);
}

#[test]
fn unwritable_error_is_io_error() {
	let error = LookupError::RunWithList {
		run: "latest".to_owned(),
	};
	let mut stdio = failing(None, Some(0));
	assert_eq!(error.fail(&mut stdio, PLAIN), Exit::IoError);
}
