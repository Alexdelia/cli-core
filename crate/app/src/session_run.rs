use std::ffi::OsString;
use std::io;
use std::path::Path;
use std::process::id as process_id;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
#[cfg(feature = "report")]
use proc::session_report;
use proc::{
	PreSessionBuffer, Runner, Session, SessionEnd, SessionError, SessionSetup, SignalSource,
	TerminalInput, session,
};
use tokio::runtime::Runtime;
#[cfg(feature = "report")]
use ui::ReportConfig;
use ui::{
	EventLog, Label, LogError, Mode, Notice, OutputOption, Prose, RunHeaderInput, RunScope, Stdio,
	TaskOutcome, Terminal, mode, prose, resource,
};

use crate::fail::fail;
use crate::{Context, Environment, Exit, OpenedRun, RunSetting};

#[derive(Clone, Copy)]
pub(super) enum SessionMode {
	#[cfg(feature = "report")]
	Report(ReportConfig),
	Standard,
}

impl SessionMode {
	fn open_log<'stdio>(
		self,
		stdio: &'stdio mut Stdio,
		root: &Path,
		header: RunHeaderInput,
		mode: Mode,
		started: Timestamp,
		retention: Duration,
	) -> Result<EventLog<'stdio>, LogError> {
		match self {
			#[cfg(feature = "report")]
			Self::Report(config) => {
				EventLog::open_report(stdio, root, header, mode, started, retention, config)
			}
			Self::Standard => EventLog::open(stdio, root, header, mode, started, retention),
		}
	}
}

enum Failure {
	Runtime(io::Error),
	Session(SessionError),
}

struct Opened<'run> {
	clock: &'run SystemClock,
	env: &'run Environment,
	pre_session: &'run PreSessionBuffer,
	runner: &'run dyn Runner,
	runtime: &'run Runtime,
	signal_source: &'run dyn SignalSource,
	terminal: Terminal,
	warning: Option<Notice>,
}

pub fn session_run<Body>(
	context: Context<'_>,
	process: Label,
	argument_list: &[OsString],
	option: OutputOption,
	body: Body,
) -> Exit
where
	Body: AsyncFnOnce(&Session<'_>) -> Exit,
{
	opened_session_run(
		context,
		process,
		argument_list,
		option,
		&|_| {},
		async move |session, _| body(session).await,
	)
}

pub fn opened_session_run<Body>(
	context: Context<'_>,
	process: Label,
	argument_list: &[OsString],
	option: OutputOption,
	on_opened: &dyn Fn(&OpenedRun),
	body: Body,
) -> Exit
where
	Body: AsyncFnOnce(&Session<'_>, OpenedRun) -> Exit,
{
	run_session(
		context,
		process,
		argument_list,
		option,
		SessionMode::Standard,
		on_opened,
		body,
	)
}

pub(super) fn run_session<Body>(
	context: Context<'_>,
	process: Label,
	argument_list: &[OsString],
	option: OutputOption,
	session_mode: SessionMode,
	on_opened: &dyn Fn(&OpenedRun),
	body: Body,
) -> Exit
where
	Body: AsyncFnOnce(&Session<'_>, OpenedRun) -> Exit,
{
	let env = context.env;
	let stdio = context.stdio;
	let mode = mode(&option, stdio.terminal(), &env.ui, context.theme);
	let terminal = *stdio.terminal();
	let root = env.log_root();
	let RunSetting {
		retention,
		scope,
		warning,
	} = context.run_setting.run_setting(env);
	let header = header(process, argument_list, env, scope);
	let ended = (context.runtime)()
		.map_err(Failure::Runtime)
		.and_then(|runtime| {
			let _entered = runtime.enter();
			let clock = (context.clock)();
			let started = clock.now();
			let opened_log =
				session_mode.open_log(&mut *stdio, &root, header, mode, started, retention);
			opened_log
				.map_err(SessionError::Log)
				.and_then(|log| {
					let run = OpenedRun {
						run_dir: log.run_dir().to_path_buf(),
						started,
					};
					on_opened(&run);
					let opened = Opened {
						clock: &clock,
						env,
						pre_session: context.pre_session,
						runner: context.runner,
						runtime: &runtime,
						signal_source: context.signal_source,
						terminal,
						warning,
					};
					drive(opened, log, run, session_mode, body)
				})
				.map_err(Failure::Session)
		});
	conclude(stdio, mode, ended)
}

fn drive<Body>(
	opened: Opened<'_>,
	log: EventLog<'_>,
	run: OpenedRun,
	session_mode: SessionMode,
	body: Body,
) -> Result<SessionEnd<Exit>, SessionError>
where
	Body: AsyncFnOnce(&Session<'_>, OpenedRun) -> Exit,
{
	let Opened {
		clock,
		env,
		pre_session,
		runner,
		runtime,
		signal_source,
		terminal,
		warning,
	} = opened;
	let setup = SessionSetup {
		clock,
		log,
		log_filter: env.log_filter.target_filter(),
		on_terminal: terminal.is_terminal,
		pre_session: pre_session.clone(),
		runner,
		runtime,
		signal_source,
		size: terminal.size,
		terminal_input: TerminalInput::process(terminal.is_terminal, env.ui.claude_code),
	};
	let run_body = async |session: &Session<'_>| {
		warn_setting(session, warning);
		warn_setting(session, env.log_filter.warning());
		let exit = body(session, run).await;
		if exit != Exit::Ok {
			session.force_failure();
		}
		exit
	};
	match session_mode {
		#[cfg(feature = "report")]
		SessionMode::Report(config) => session_report(setup, config, run_body),
		SessionMode::Standard => session(setup, run_body),
	}
}

fn conclude(stdio: &mut Stdio, mode: Mode, ended: Result<SessionEnd<Exit>, Failure>) -> Exit {
	match ended {
		Ok(end) => session_exit(&end),
		Err(Failure::Runtime(error)) => fail(stdio, mode, &not_started(&error), Exit::OsError),
		Err(Failure::Session(SessionError::Log(error))) => log_failure(stdio, mode, &error),
		Err(Failure::Session(SessionError::Listen(error))) => {
			fail(stdio, mode, &not_listening(&error), Exit::OsError)
		}
	}
}

fn warn_setting(session: &Session<'_>, warning: Option<Notice>) {
	if let Some(notice) = warning {
		session.warn(None, notice);
	}
}

pub(crate) fn session_exit(end: &SessionEnd<Exit>) -> Exit {
	match (end.interrupt, end.value, end.outcome) {
		(Some(interrupt), _, _) => Exit::signaled(interrupt.number()),
		(None, Exit::Ok, TaskOutcome::Failed) => Exit::OsError,
		(None, exit, _) => exit,
	}
}

fn header(
	process: Label,
	argument_list: &[OsString],
	env: &Environment,
	scope: Option<RunScope>,
) -> RunHeaderInput {
	RunHeaderInput {
		argv: argument_list
			.iter()
			.map(|argument| argument.to_string_lossy().into_owned())
			.collect(),
		cwd: env
			.cwd
			.as_ref()
			.map_or_default(|cwd| cwd.to_string_lossy().into_owned()),
		pid: process_id(),
		process,
		#[cfg(feature = "report")]
		report_mode: false,
		scope,
		version: env.app.version.to_owned(),
	}
}

#[must_use]
pub fn not_started(error: &io::Error) -> Prose {
	prose!("cannot start the runtime: {}", resource::io_error(error))
}

#[must_use]
pub fn not_listening(error: &io::Error) -> Prose {
	prose!("cannot listen for signals: {}", resource::io_error(error))
}

fn log_failure(stdio: &mut Stdio, mode: Mode, error: &LogError) -> Exit {
	if error.is_broken_pipe() {
		return Exit::from(error);
	}
	fail(stdio, mode, &error.prose(), Exit::from(error))
}
