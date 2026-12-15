use std::fs;
use std::path::{Path, PathBuf};

use clock::SystemClock;
use jiff::Timestamp;
use tempfile::TempDir;
use tokio::runtime::Builder;
#[cfg(feature = "report")]
use ui::ReportConfig;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::recorded;
use ui::test_support::run_input::at;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{EVENT_FILE_NAME, EventLog, Mode, Record, Stdio};

use super::paused_input::{EventWriterOpener, PausedInput};
use super::run_input::header;
#[cfg(feature = "report")]
use crate::session::session_report;
use crate::session::{Session, SessionEnd, SessionError, SessionSetup, bounded_session, session};

pub(crate) struct PausedRun<T> {
	pub end: SessionEnd<T>,
	pub event_text: String,
	pub record_list: Vec<Record>,
}

pub(crate) struct HeldRun<T> {
	pub out: String,
	pub run: PausedRun<T>,
}

pub(crate) struct TtyRun<T> {
	pub run: PausedRun<T>,
	pub run_log: String,
	pub screen: Vec<u8>,
}

pub(super) fn tty_run<T>(
	input: PausedInput<'_>,
	out: &SharedBuffer,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> TtyRun<T> {
	let (end, run_dir, _tmp) = run(input, body);
	TtyRun {
		run: read_back(end.unwrap(), &run_dir),
		screen: out.text().unwrap().into_bytes(),
		run_log: fs::read_to_string(run_dir.join("run.log")).unwrap(),
	}
}

pub(super) fn paused_run<T>(
	input: PausedInput<'_>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> PausedRun<T> {
	let (end, run_dir, _tmp) = run(input, body);
	read_back(end.unwrap(), &run_dir)
}

fn read_back<T>(end: SessionEnd<T>, run_dir: &Path) -> PausedRun<T> {
	PausedRun {
		end,
		event_text: fs::read_to_string(run_dir.join(EVENT_FILE_NAME)).unwrap(),
		record_list: recorded(run_dir).unwrap(),
	}
}

pub(super) fn run<T>(
	mut input: PausedInput<'_>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> (Result<SessionEnd<T>, SessionError>, PathBuf, TempDir) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let runtime = Builder::new_current_thread()
		.enable_all()
		.start_paused(true)
		.build()
		.unwrap();
	let _entered = runtime.enter();
	let system = SystemClock::at(at(0));
	let clock = input.clock.unwrap_or(&system);
	#[cfg(feature = "report")]
	let report = input.report;
	let log = open_log(
		&mut input.stdio,
		&root,
		input.mode,
		input.event_opener,
		clock.now(),
		#[cfg(feature = "report")]
		report,
	);
	let run_dir = log.run_dir().to_path_buf();
	let setup = SessionSetup {
		log,
		runtime: &runtime,
		runner: input.runner,
		clock,
		signal_source: input.signal_source,
		on_terminal: input.on_terminal,
		size: input.size,
		terminal_input: input.terminal_input,
		log_filter: input.log_filter,
		pre_session: input.pre_session,
	};
	#[cfg(feature = "report")]
	let ended = match report {
		Some(config) => session_report(setup, config, body),
		None => match input.limit {
			Some(limit) => bounded_session(setup, limit, body),
			None => session(setup, body),
		},
	};
	#[cfg(not(feature = "report"))]
	let ended = match input.limit {
		Some(limit) => bounded_session(setup, limit, body),
		None => session(setup, body),
	};
	(ended, run_dir, tmp)
}

#[cfg(feature = "report")]
fn open_log<'stdio>(
	stdio: &'stdio mut Stdio,
	root: &Path,
	mode: Mode,
	opener: Option<&EventWriterOpener>,
	at: Timestamp,
	report: Option<ReportConfig>,
) -> EventLog<'stdio> {
	if let Some(config) = report {
		return EventLog::open_report(stdio, root, header(), mode, at, DEFAULT_RETENTION, config)
			.unwrap();
	}
	open_plain_log(stdio, root, mode, opener, at)
}

#[cfg(not(feature = "report"))]
fn open_log<'stdio>(
	stdio: &'stdio mut Stdio,
	root: &Path,
	mode: Mode,
	opener: Option<&EventWriterOpener>,
	at: Timestamp,
) -> EventLog<'stdio> {
	open_plain_log(stdio, root, mode, opener, at)
}

fn open_plain_log<'stdio>(
	stdio: &'stdio mut Stdio,
	root: &Path,
	mode: Mode,
	opener: Option<&EventWriterOpener>,
	at: Timestamp,
) -> EventLog<'stdio> {
	match opener {
		Some(writer_opener) => EventLog::open_with(stdio, root, header(), mode, at, writer_opener),
		None => EventLog::open(stdio, root, header(), mode, at, DEFAULT_RETENTION),
	}
	.unwrap()
}
