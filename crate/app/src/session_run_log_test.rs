use crate::test_support::demo_app::DEMO;
use crate::test_support::sandbox::Sandbox;
use crate::test_support::session_run_call::{header_list, run_default};
use crate::{AppId, Exit, session_run};
use log_filter::LogFilter;
use std::io;
use std::path::Path;
use ui::test_support::captured_on::captured_on;
use ui::test_support::recorded::event_list;
use ui::{Event, OutputOption, Terminal, label};

fn emit_probe() {
	tracing::debug!(target: "cli::probe", "kept by the fallback");
	tracing::trace!(target: "cli::probe", "dropped by the fallback");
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
