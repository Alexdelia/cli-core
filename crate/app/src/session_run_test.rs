use std::cell::RefCell;
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::slice;
use std::time::Duration;

use jiff::SignedDuration;
use jiff::tz::TimeZone;
use log_filter::LogFilter;
use proc::test_support::refused_interrupt::RefusedInterrupt;
use proc::{Interrupt, SessionEnd};
use ui::run_dir::RunId;
use ui::test_support::captured::closed_stdout;
use ui::test_support::captured_on::captured_on;
use ui::test_support::recorded::event_list;
use ui::test_support::run_input::START;
use ui::{Event, Notice, OutputOption, RunScope, TaskOutcome, Terminal, label, prose, resource};

use crate::session_run::session_exit;
use crate::test_support::demo_app::DEMO;
use crate::test_support::sandbox::Sandbox;
use crate::{
	AppId, Context, Environment, Exit, RunSetting, RunSettingSource, opened_session_run,
	session_run,
};

const BODY_EXIT: Exit = Exit::Code(5);

struct ScriptedRunSetting(RunSetting);

impl RunSettingSource for ScriptedRunSetting {
	fn run_setting(&self, _env: &Environment) -> RunSetting {
		self.0.clone()
	}
}

fn end(value: Exit, outcome: TaskOutcome, interrupt: Option<Interrupt>) -> SessionEnd<Exit> {
	SessionEnd {
		value,
		outcome,
		interrupt,
	}
}

fn run_adjusted(
	sandbox: &Sandbox,
	source: &dyn RunSettingSource,
	body_exit: Exit,
	adjust: fn(Context<'_>) -> Context<'_>,
) -> (Exit, String, String) {
	let mut captured = captured_on(Terminal::default());
	let context = Context {
		run_setting: source,
		..sandbox.context(&mut captured.stdio)
	};
	let exit = session_run(
		adjust(context),
		label!("exec"),
		&[],
		OutputOption::default(),
		async move |_| body_exit,
	);
	(
		exit,
		captured.out.text().unwrap(),
		captured.err.text().unwrap(),
	)
}

fn run_default(sandbox: &Sandbox) -> (Exit, String, String) {
	run_adjusted(sandbox, &sandbox.run_setting, BODY_EXIT, |context| context)
}

fn run_failing(
	sandbox: &Sandbox,
	adjust: fn(Context<'_>) -> Context<'_>,
) -> (Exit, String, String) {
	run_adjusted(sandbox, &sandbox.run_setting, BODY_EXIT, adjust)
}

fn run_with_setting(sandbox: &Sandbox, setting: RunSetting) -> (Exit, String, String) {
	run_adjusted(
		sandbox,
		&ScriptedRunSetting(setting),
		BODY_EXIT,
		|context| context,
	)
}

fn emit_probe() {
	tracing::debug!(target: "cli::probe", "kept by the fallback");
	tracing::trace!(target: "cli::probe", "dropped by the fallback");
}

fn header_list(sandbox: &Sandbox) -> Vec<ui::RunHeader> {
	event_list(&sandbox.latest_run())
		.unwrap()
		.into_iter()
		.filter_map(|event| {
			if let Event::RunStarted(header) = event {
				Some(header)
			} else {
				None
			}
		})
		.collect()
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
fn interrupt_exit_is_128_plus_its_signal() {
	let interrupted = Some(Interrupt::Interrupt);
	assert_eq!(
		session_exit(&end(Exit::Code(3), TaskOutcome::Failed, interrupted)),
		Exit::Code(130)
	);
	assert_eq!(
		session_exit(&end(
			Exit::Ok,
			TaskOutcome::Passed,
			Some(Interrupt::Terminate)
		)),
		Exit::Code(143)
	);
}

#[test]
fn failed_release_after_an_ok_body_is_os_error() {
	assert_eq!(
		session_exit(&end(Exit::Ok, TaskOutcome::Failed, None)),
		Exit::OsError
	);
}

#[test]
fn body_exit_is_kept_otherwise() {
	assert_eq!(
		session_exit(&end(Exit::Code(3), TaskOutcome::Failed, None)),
		Exit::Code(3)
	);
	assert_eq!(
		session_exit(&end(Exit::Ok, TaskOutcome::Passed, None)),
		Exit::Ok
	);
}

fn probe_run(log_filter: LogFilter) -> (Exit, String, Vec<String>) {
	let mut sandbox = Sandbox::new().unwrap();
	sandbox.env.log_filter = log_filter;
	let mut captured = captured_on(Terminal::default());
	let exit = session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		async |_| {
			emit_probe();
			Exit::Ok
		},
	);
	let probe_list = event_list(&sandbox.latest_run())
		.unwrap()
		.into_iter()
		.filter_map(|event| {
			if let Event::Debug {
				target,
				message,
				level: _level,
			} = event
				&& target == "cli::probe"
			{
				Some(message)
			} else {
				None
			}
		})
		.collect();
	(exit, captured.err.text().unwrap(), probe_list)
}

#[test]
fn invalid_log_filter_warns_once_and_runs() {
	let (exit, err, probe_list) = probe_run(LogFilter::parse("DEMO_LOG", Some("once=loud")));
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		err,
		"warning: DEMO_LOG=once=loud is not a log filter, DEMO_LOG=debug applies\n"
	);
	assert_eq!(probe_list, ["kept by the fallback"]);
}

#[test]
fn trace_level_log_filter_records_every_probe() {
	let (exit, err, probe_list) = probe_run(LogFilter::parse("DEMO_LOG", Some("cli::probe=trace")));
	assert_eq!(exit, Exit::Ok);
	assert!(err.is_empty(), "{err}");
	assert_eq!(
		probe_list,
		["kept by the fallback", "dropped by the fallback"]
	);
}

#[test]
fn header_carries_the_app_version_and_cwd() {
	let sandbox = Sandbox::new().unwrap();
	assert_eq!(run_default(&sandbox).0, Exit::Code(5));
	let [header] = header_list(&sandbox).try_into().unwrap();
	assert_eq!(header.version, "1.2.3");
	assert_eq!(Path::new(&header.cwd), sandbox.dir.path());
	assert_eq!(header.process, label!("exec"));
}

#[test]
fn header_cwd_is_empty_when_unreadable() {
	let mut sandbox = Sandbox::new().unwrap();
	sandbox.env.cwd = Err(io::Error::from(io::ErrorKind::NotFound));
	assert_eq!(run_default(&sandbox).0, Exit::Code(5));
	let [header] = header_list(&sandbox).try_into().unwrap();
	assert_eq!(header.cwd, "");
}

#[test]
fn header_carries_the_arguments() {
	let sandbox = Sandbox::new().unwrap();
	let mut captured = captured_on(Terminal::default());
	let exit = session_run(
		sandbox.context(&mut captured.stdio),
		label!("exec"),
		&["one".into(), "two".into()],
		OutputOption::default(),
		async |_| Exit::Ok,
	);
	assert_eq!(exit, Exit::Ok);
	let [header] = header_list(&sandbox).try_into().unwrap();
	assert_eq!(header.argv, ["one", "two"]);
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
fn run_setting_scope_reaches_the_header() {
	let sandbox = Sandbox::new().unwrap();
	let scope = RunScope {
		label: "demo-1".to_owned(),
		path: "/work/one".to_owned(),
	};
	let (_, _, err) = run_with_setting(
		&sandbox,
		RunSetting {
			scope: Some(scope.clone()),
			..RunSetting::DEFAULT
		},
	);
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

#[test]
fn body_exit_passes_through_a_clean_session() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_default(&sandbox);
	assert_eq!(exit, Exit::Code(5));
	assert!(err.is_empty(), "{err}");
}

#[test]
fn ok_body_keeps_the_session_ok() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_adjusted(&sandbox, &sandbox.run_setting, Exit::Ok, |context| context);
	assert_eq!(exit, Exit::Ok);
	assert!(err.is_empty(), "{err}");
}

#[test]
fn runtime_failure_is_os_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, out, err) = run_failing(&sandbox, |context| Context {
		runtime: || Err(io::Error::from(io::ErrorKind::OutOfMemory)),
		..context
	});
	assert_eq!(exit, Exit::OsError);
	assert_eq!(out, "");
	assert_eq!(err.lines().count(), 1, "{err}");
	assert!(err.contains("cannot start the runtime"), "{err}");
	assert!(!sandbox.app_root().exists());
}

#[test]
fn listen_failure_is_os_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_failing(&sandbox, |context| Context {
		signal_source: &RefusedInterrupt,
		..context
	});
	assert_eq!(exit, Exit::OsError);
	assert!(err.contains("cannot listen for signals"), "{err}");
}

#[test]
fn unwritable_tmpdir_is_cant_create() {
	let blocker = tempfile::NamedTempFile::new().unwrap();
	let sandbox = Sandbox::new().unwrap().with_tmpdir(blocker.path());
	let (exit, _, err) = run_default(&sandbox);
	assert_eq!(exit, Exit::CantCreate);
	assert_eq!(err.lines().count(), 1, "{err}");
}

#[test]
fn log_failure_wins_over_an_interrupt() {
	let sandbox = Sandbox::new()
		.unwrap()
		.interrupted(vec![(Duration::ZERO, Interrupt::Interrupt)]);
	let (mut stdio, err) = closed_stdout();
	let exit = session_run(
		sandbox.context(&mut stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		async |session| {
			session.info(None, vec![resource::label(label!("demo"))]);
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::IoError);
	assert_eq!(err.text().unwrap(), "");
}

#[test]
fn recorded_runs_live_under_the_app_name() {
	let mut sandbox = Sandbox::new().unwrap();
	sandbox.env.app = AppId {
		name: "other-app",
		..DEMO
	};
	assert_eq!(run_default(&sandbox).0, Exit::Code(5));
	let latest = sandbox
		.dir
		.path()
		.join("other-app-1000")
		.join("log")
		.join("latest");
	assert!(latest.exists());
	assert_eq!(sandbox.latest_run(), latest);
}
