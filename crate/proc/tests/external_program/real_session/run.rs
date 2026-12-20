use std::path::Path;

use clock::{Clock as _, SystemClock};
use proc::{Runner, Session, SessionSetup, SignalSource, session};
use tokio::runtime::Runtime;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::recorded;
use ui::{EventLog, RunHeaderInput, label};

use super::console::{Console, Screen, console};
use super::real_run::RealRun;
use super::session_entry::current_thread_runtime;

fn header() -> RunHeaderInput {
	RunHeaderInput {
		process: label!("exec"),
		argv: vec!["demo".to_owned(), "exec".to_owned()],
		cwd: "/".to_owned(),
		pid: 4242,
		version: "0.1.0".to_owned(),
		#[cfg(feature = "report")]
		report_mode: false,
		scope: None,
	}
}

pub(super) fn run<T>(
	screen: Screen,
	runner: &dyn Runner,
	signal_source: &dyn SignalSource,
	body: impl AsyncFnOnce(&Session<'_>, &Path) -> T,
) -> RealRun<T> {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	run_in(&runtime, console(screen), runner, signal_source, body)
}

pub(super) fn run_in<T>(
	runtime: &Runtime,
	console: Console,
	runner: &dyn Runner,
	signal_source: &dyn SignalSource,
	body: impl AsyncFnOnce(&Session<'_>, &Path) -> T,
) -> RealRun<T> {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let clock = SystemClock::start();
	let Console {
		input,
		mode,
		on_terminal,
		size,
		mut stdio,
	} = console;
	let header = header();
	let log = EventLog::open(
		&mut stdio,
		&root,
		header,
		mode,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let setup = SessionSetup {
		log,
		runtime,
		runner,
		clock: &clock,
		signal_source,
		on_terminal,
		size,
		terminal_input: input,
		log_filter: proc::default_log_filter(),
		pre_session: proc::PreSessionBuffer::default(),
	};
	let end = session(setup, async |session| body(session, &run_dir).await).unwrap();
	RealRun {
		value: end.value,
		record_list: recorded(&run_dir).unwrap(),
		elapsed: clock.elapsed(),
		interrupt: end.interrupt,
		run_dir,
		_tmp: tmp,
	}
}
