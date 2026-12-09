use std::fs;
use std::path::PathBuf;

use app::test_support::sandbox::Sandbox;
use app::{Exit, RunSetting};
use ui::test_support::captured::{Captured, failing};
use ui::test_support::captured_on::captured_on;
use ui::test_support::preset_mode::PLAIN;
use ui::{Notice, Terminal, label, prose};

use crate::test_support::recorded_run::{FINISHED, recorded};
use crate::test_support::scoped_app::{FIRST, SECOND, inside, scoped};
use crate::{ResolvedRun, RunChoice, resolved_run};

const IN_FIRST: &str = "2026-10-23T15:30:01+02:00_hello_1";
const IN_SECOND: &str = "2026-10-23T15:30:02+02:00_hello_1";
const OUTSIDE: &str = "2026-10-23T15:30:03+02:00_hello_1";

fn resolved_in(
	sandbox: &Sandbox,
	choice: &RunChoice,
	any_scope: bool,
) -> (Result<ResolvedRun, Exit>, Captured) {
	let mut captured = captured_on(Terminal::default());
	let resolved = resolved_run(
		&mut captured.stdio,
		PLAIN,
		&sandbox.env,
		&sandbox.run_setting,
		choice,
		any_scope,
	);
	(resolved, captured)
}

fn found(sandbox: &Sandbox, choice: &RunChoice, any_scope: bool) -> PathBuf {
	resolved_in(sandbox, choice, any_scope).0.unwrap().dir
}

fn refused(sandbox: &Sandbox, choice: &RunChoice, any_scope: bool) -> (Exit, String) {
	let (resolved, captured) = resolved_in(sandbox, choice, any_scope);
	(resolved.unwrap_err(), captured.err.text().unwrap())
}

fn hello() -> RunChoice {
	RunChoice::Process(label!("hello"))
}

fn run(name: &str) -> RunChoice {
	RunChoice::Run(name.to_owned())
}

fn recorded_triple(sandbox: Sandbox) -> Sandbox {
	recorded(&sandbox, IN_FIRST, label!("hello"), Some(FIRST), FINISHED).unwrap();
	recorded(&sandbox, IN_SECOND, label!("hello"), Some(SECOND), FINISHED).unwrap();
	recorded(&sandbox, OUTSIDE, label!("hello"), None, FINISHED).unwrap();
	sandbox
}

#[test]
fn report_tool_picks_latest_of_this_scope() {
	for (run_setting, expected) in [
		(inside(FIRST), IN_FIRST),
		(inside(SECOND), IN_SECOND),
		(RunSetting::DEFAULT, OUTSIDE),
	] {
		let sandbox = recorded_triple(scoped(Sandbox::new().unwrap(), run_setting));
		assert_eq!(
			found(&sandbox, &hello(), false),
			sandbox.log_root().join(expected)
		);
	}
	let sandbox = recorded_triple(scoped(Sandbox::new().unwrap(), inside(FIRST)));
	assert_eq!(
		found(&sandbox, &hello(), true),
		sandbox.log_root().join(OUTSIDE)
	);
}

#[test]
fn report_tool_without_a_run_names_the_process_and_its_scope() {
	let sandbox = scoped(Sandbox::new().unwrap(), inside(FIRST));
	recorded(&sandbox, IN_SECOND, label!("hello"), Some(SECOND), FINISHED).unwrap();
	assert_eq!(
		refused(&sandbox, &hello(), false),
		(
			Exit::Unavailable,
			"error: no run of hello in this workspace /srv/first\nhelp: --any-workspace searches every workspace\n"
				.to_owned()
		)
	);
	let outside = scoped(Sandbox::new().unwrap(), RunSetting::DEFAULT);
	recorded(&outside, IN_SECOND, label!("hello"), Some(SECOND), FINISHED).unwrap();
	assert_eq!(
		refused(&outside, &hello(), false),
		(
			Exit::Unavailable,
			"error: no run of hello outside any workspace\nhelp: --any-workspace searches every workspace\n"
				.to_owned()
		)
	);
	assert_eq!(
		refused(&sandbox, &RunChoice::Process(label!("exec")), true),
		(
			Exit::Unavailable,
			format!(
				"error: no run of exec under {}\n",
				sandbox.log_root().display()
			)
		)
	);
}

#[test]
fn any_scope_with_a_run_name_is_usage_error() {
	let sandbox = recorded_triple(scoped(Sandbox::new().unwrap(), inside(FIRST)));
	for selector in ["latest", "2026"] {
		assert_eq!(
			refused(&sandbox, &run(selector), true),
			(
				Exit::Usage,
				format!("error: --any-workspace takes a tool name, not run {selector}\n")
			),
			"{selector}"
		);
	}
}

#[test]
fn app_without_scope_searches_every_scope() {
	let sandbox = Sandbox::new().unwrap().with_run_setting(inside(SECOND));
	recorded(&sandbox, IN_FIRST, label!("hello"), Some(FIRST), FINISHED).unwrap();
	assert_eq!(
		found(&sandbox, &hello(), false),
		sandbox.log_root().join(IN_FIRST)
	);
	assert_eq!(
		found(&sandbox, &run(IN_FIRST), true),
		sandbox.log_root().join(IN_FIRST)
	);
	assert_eq!(
		refused(&sandbox, &RunChoice::Process(label!("exec")), false),
		(
			Exit::Unavailable,
			format!(
				"error: no run of exec under {}\n",
				sandbox.log_root().display()
			)
		)
	);
}

#[test]
fn report_tool_with_a_broken_config_warns_and_searches_every_scope() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = scoped(Sandbox::new().unwrap(), broken);
	recorded(&sandbox, IN_FIRST, label!("hello"), Some(FIRST), FINISHED).unwrap();
	let (resolved, captured) = resolved_in(&sandbox, &hello(), false);
	assert_eq!(resolved.unwrap().dir, sandbox.log_root().join(IN_FIRST));
	assert_eq!(
		captured.err.text().unwrap(),
		"warning: unknown key run.agee\n"
	);
}

#[test]
fn run_name_does_not_read_the_run_setting() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = scoped(Sandbox::new().unwrap(), broken);
	recorded(&sandbox, IN_FIRST, label!("hello"), Some(FIRST), FINISHED).unwrap();
	let (resolved, captured) = resolved_in(&sandbox, &run(IN_FIRST), false);
	assert_eq!(resolved.unwrap().dir, sandbox.log_root().join(IN_FIRST));
	assert_eq!(captured.err.text().unwrap(), "");
}

#[test]
fn resolved_run_carries_the_log_root() {
	let sandbox = recorded_triple(Sandbox::new().unwrap());
	let resolved = resolved_in(&sandbox, &run(IN_SECOND), false).0.unwrap();
	assert_eq!(resolved.dir, sandbox.log_root().join(IN_SECOND));
	assert_eq!(resolved.log_root, sandbox.log_root());
}

#[test]
fn replay_by_unique_prefix() {
	let sandbox = recorded_triple(Sandbox::new().unwrap());
	assert_eq!(
		found(&sandbox, &run(OUTSIDE.get(..20).unwrap()), false),
		sandbox.log_root().join(OUTSIDE)
	);
}

#[test]
fn replay_prefix_ambiguous_lists_candidate() {
	let sandbox = recorded_triple(Sandbox::new().unwrap());
	let (resolved, captured) = resolved_in(&sandbox, &run("2026"), false);
	assert_eq!(resolved.unwrap_err(), Exit::Usage);
	assert_eq!(captured.out.text().unwrap(), "");
	assert_eq!(
		captured.err.text().unwrap(),
		format!("error: run 2026 is ambiguous, candidates: {IN_FIRST} {IN_SECOND} {OUTSIDE}\n")
	);
}

#[test]
fn replay_no_run_is_unavailable() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(
		refused(&sandbox, &run("latest"), false),
		(
			Exit::Unavailable,
			format!(
				"error: no run recorded yet under {}\n",
				sandbox.log_root().display()
			)
		)
	);
	assert!(!sandbox.app_root().exists());
}

#[test]
fn report_unknown_prefix_is_unavailable() {
	let sandbox = recorded_triple(Sandbox::new().unwrap());
	let (exit, err) = refused(&sandbox, &run("1999"), false);
	assert_eq!(exit, Exit::Unavailable);
	assert!(err.ends_with(" starts with 1999\n"), "{err}");
}

#[test]
fn replay_unreadable_root_is_io_error() {
	let blocker = tempfile::NamedTempFile::new().unwrap();
	let sandbox = Sandbox::new().unwrap().with_tmpdir(blocker.path());
	for choice in [run("latest"), hello()] {
		let (exit, err) = refused(&sandbox, &choice, false);
		assert_eq!(exit, Exit::IoError, "{choice:?}");
		assert!(err.starts_with("error: cannot read runs under "), "{err}");
	}
}

#[test]
fn unwritable_lookup_error_is_io_error() {
	let sandbox = Sandbox::new().unwrap();
	fs::create_dir_all(sandbox.log_root()).unwrap();
	let mut stdio = failing(None, Some(0));
	let resolved = resolved_run(
		&mut stdio,
		PLAIN,
		&sandbox.env,
		&sandbox.run_setting,
		&run("latest"),
		false,
	);
	assert_eq!(resolved.err(), Some(Exit::IoError));
}

#[test]
fn unwritable_warning_is_io_error() {
	let broken = RunSetting {
		warning: Some(Notice::from(prose!("unknown key run.agee"))),
		..RunSetting::DEFAULT
	};
	let sandbox = recorded_triple(Sandbox::new().unwrap().with_run_setting(broken));
	let mut stdio = failing(None, Some(0));
	let resolved = resolved_run(
		&mut stdio,
		PLAIN,
		&sandbox.env,
		&sandbox.run_setting,
		&hello(),
		false,
	);
	assert_eq!(resolved.err(), Some(Exit::IoError));
}
