use crate::test_support::fixed_run_setting::FixedRunSetting;
use crate::test_support::sandbox::Sandbox;
use crate::test_support::session_run_call::{BODY_EXIT, header_list, run_adjusted, run_default};
use crate::{Context, Exit, RunSetting, opened_session_run};
use jiff::SignedDuration;
use jiff::tz::TimeZone;
use proc::test_support::refused_interrupt::RefusedInterrupt;
use std::cell::RefCell;
use std::fs::File;
use std::path::PathBuf;
use std::slice;
use std::time::Duration;
use ui::run_dir::RunId;
use ui::test_support::captured_on::captured_on;
use ui::test_support::recorded::event_list;
use ui::test_support::run_input::START;
use ui::{Event, Notice, OutputOption, RunScope, Terminal, label, prose};

fn run_with_setting(sandbox: &Sandbox, setting: RunSetting) -> (Exit, String, String) {
	run_adjusted(sandbox, &FixedRunSetting(setting), BODY_EXIT, |context| {
		context
	})
}

fn past_run(sandbox: &Sandbox, hour_before_start: i64) -> PathBuf {
	let at = START
		.checked_sub(SignedDuration::from_hours(hour_before_start))
		.unwrap()
		.to_zoned_datetime(TimeZone::UTC);
	let name = RunId::new(at.clone(), label!("exec"), 1).to_string();
	let run_dir = sandbox.recorded_run(&name, "").unwrap();
	File::options()
		.write(true)
		.open(run_dir.join("events.jsonl"))
		.unwrap()
		.set_modified(at.timestamp().try_into().unwrap())
		.unwrap();
	run_dir
}

#[test]
fn run_without_a_run_setting_records_no_scope_quietly() {
	let sandbox = Sandbox::new().unwrap();
	let (_, _, err) = run_default(&sandbox);
	assert!(err.is_empty(), "{err}");
	let [header] = header_list(&sandbox).try_into().unwrap();
	assert_eq!(header.scope, None);
}

#[test]
fn fixed_run_setting_scope_reaches_the_header() {
	let scope = RunScope {
		label: "demo-1".to_owned(),
		path: "/work/one".to_owned(),
	};
	let sandbox = Sandbox::new().unwrap().with_run_setting(RunSetting {
		scope: Some(scope.clone()),
		..RunSetting::DEFAULT
	});
	let (_, _, err) = run_default(&sandbox);
	assert!(err.is_empty(), "{err}");
	let [header] = header_list(&sandbox).try_into().unwrap();
	assert_eq!(header.scope, Some(scope));
}

#[test]
fn run_setting_warning_is_shown() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_with_setting(
		&sandbox,
		RunSetting {
			warning: Some(Notice::from(prose!("setting is odd"))),
			..RunSetting::DEFAULT
		},
	);
	assert_eq!(exit, Exit::Code(5));
	assert_eq!(err, "warning: setting is odd\n");
	let warning_list: Vec<Event> = event_list(&sandbox.latest_run())
		.unwrap()
		.into_iter()
		.filter(|event| matches!(event, Event::Warn(_)))
		.collect();
	assert_eq!(warning_list.len(), 1, "{warning_list:?}");
}

#[test]
fn retention_comes_from_the_run_setting() {
	let sandbox = Sandbox::new().unwrap();
	let old = past_run(&sandbox, 48);
	let young = past_run(&sandbox, 2);
	let (exit, _, _) = run_with_setting(
		&sandbox,
		RunSetting {
			retention: Duration::from_hours(24),
			..RunSetting::DEFAULT
		},
	);
	assert_eq!(exit, Exit::Code(5));
	assert!(!old.exists());
	assert!(young.is_dir());
}

#[test]
fn default_run_setting_sweeps_with_a_seven_day_age() {
	let sandbox = Sandbox::new().unwrap();
	let old = past_run(&sandbox, 8 * 24);
	let young = past_run(&sandbox, 3 * 24);
	assert_eq!(run_default(&sandbox).0, Exit::Code(5));
	assert!(!old.exists());
	assert!(young.is_dir());
}

#[test]
fn opened_run_names_the_run_dir_and_start() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let mut seen = None;
	let announced = RefCell::new(Vec::new());
	let exit = opened_session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		&|opened| announced.borrow_mut().push(opened.clone()),
		async |_, opened| {
			seen = Some(opened);
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::Ok);
	let opened = seen.unwrap();
	assert_eq!(announced.into_inner(), slice::from_ref(&opened));
	assert_eq!(opened.started, START);
	assert_eq!(opened.run_dir.parent().unwrap(), sandbox.log_root());
	assert_eq!(
		opened.run_dir.canonicalize().unwrap(),
		sandbox.latest_run().canonicalize().unwrap()
	);
}

#[test]
fn opened_callback_runs_even_when_the_session_cannot_listen() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let announced = RefCell::new(Vec::new());
	let exit = opened_session_run(
		Context {
			signal_source: &RefusedInterrupt,
			..sandbox.context(&mut captured.stdio)
		},
		label!("exec"),
		&[],
		OutputOption::default(),
		&|opened| announced.borrow_mut().push(opened.clone()),
		async |_, _| Exit::Ok,
	);
	assert_eq!(exit, Exit::OsError);
	let [opened] = announced.into_inner().try_into().unwrap();
	assert!(opened.run_dir.is_dir());
}
