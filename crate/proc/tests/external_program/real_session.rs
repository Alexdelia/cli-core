use std::env;
use std::fs::{self, File};
use std::io;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use proc::test_support::debug_record::debug_list;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::test_support::user_terminal::UserTerminal;
use proc::{
	Interrupt, ProcessSignal, Program, Real, Runner, Session, SessionSetup, SignalSource,
	TerminalInput, UninheritedEnv, session,
};
use tempfile::TempDir;
use tokio::runtime::{Builder, Runtime};
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::captured_polling::captured_polling;
use ui::test_support::polling_stdio::polling_stdio;
use ui::test_support::preset_mode::{PLAIN, TTY};
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::recorded;
use ui::test_support::size_handle::SizeHandle;
use ui::{
	ChildExit, ChildLine, EnvOverride, Event, EventLog, Mode, Record, RunHeaderInput, Stdio,
	Stream, TaskOutcome, Terminal, TerminalSize, UiEnv, label,
};

pub(crate) const PIPE_PROBE: &str = r#"
{ [ -t 1 ] || [ -t 2 ]; } && echo tty || echo pipe
pager="${PAGER-}${GIT_PAGER-}${PSQL_PAGER-}${MANPAGER-}${GH_PAGER-}${SYSTEMD_PAGER-}"
[ "$pager" = catcatcatcatcatcat ] && echo paged || echo unpaged
"#;

pub(crate) const REAL: Real = Real::new(UninheritedEnv::NONE);

const LIVE_SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };

pub(crate) struct RealRun<T> {
	pub _tmp: TempDir,
	pub elapsed: Duration,
	pub interrupt: Option<Interrupt>,
	pub record_list: Vec<Record>,
	pub run_dir: PathBuf,
	pub value: T,
}

impl<T, R> RealRun<(T, R)> {
	fn split(self) -> (RealRun<T>, R) {
		let Self {
			_tmp: tmp,
			elapsed,
			interrupt,
			record_list,
			run_dir,
			value: (value, rest),
		} = self;
		let run = RealRun {
			_tmp: tmp,
			elapsed,
			interrupt,
			record_list,
			run_dir,
			value,
		};
		(run, rest)
	}
}

impl<T> RealRun<T> {
	pub(crate) fn task_log(&self, label: &str) -> String {
		fs::read_to_string(self.run_dir.join(format!("{label}.log"))).unwrap()
	}
}

#[derive(Clone, Copy)]
pub(crate) enum Time {
	Paused,
	Real,
}

pub(crate) struct InteractiveRun<T> {
	pub cooked: bool,
	pub run: RealRun<T>,
	pub screen: Vec<u8>,
}

impl<T> InteractiveRun<T> {
	pub(crate) fn shows(&self, text: &[u8]) -> bool {
		self.screen.windows(text.len()).any(|window| window == text)
	}
}

enum Screen {
	Live(SizeHandle),
	OwnStdio,
	Pipe,
	Terminal(Option<TerminalSize>),
}

struct Console {
	input: Option<TerminalInput>,
	mode: Mode,
	on_terminal: bool,
	size: Option<TerminalSize>,
	stdio: Stdio,
}

pub(crate) fn current_thread_runtime() -> Runtime {
	Builder::new_current_thread().enable_all().build().unwrap()
}

pub(crate) fn live_size() -> SizeHandle {
	SizeHandle::new(Some(LIVE_SIZE))
}

pub(crate) fn real_session<T>(body: impl AsyncFnOnce(&Session<'_>) -> T) -> RealRun<T> {
	real_session_interrupted(Vec::new(), body)
}

pub(crate) fn real_live_session<T>(
	size: SizeHandle,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	real_live_session_interrupted(size, Vec::new(), body)
}

pub(crate) fn real_live_session_interrupted<T>(
	size: SizeHandle,
	interrupt_list: Vec<(Duration, Interrupt)>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	run(
		Screen::Live(size),
		&REAL,
		&ScriptedInterrupt::new(interrupt_list),
		async move |session, _| body(session).await,
	)
}

pub(crate) fn real_live_session_signaled<T>(
	size: SizeHandle,
	body: impl AsyncFnOnce(&Session<'_>, &Path) -> T,
) -> RealRun<T> {
	run(Screen::Live(size), &REAL, &ProcessSignal, body)
}

pub(crate) fn real_session_signaled<T>(body: impl AsyncFnOnce(&Session<'_>) -> T) -> RealRun<T> {
	run(
		Screen::Pipe,
		&REAL,
		&ProcessSignal,
		async move |session, _| body(session).await,
	)
}

pub(crate) fn real_terminal_session<T>(
	size: Option<TerminalSize>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	real_terminal_session_on(&REAL, size, body)
}

pub(crate) fn real_terminal_session_on<T>(
	runner: &dyn Runner,
	size: Option<TerminalSize>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	run(
		Screen::Terminal(size),
		runner,
		&ScriptedInterrupt::new(Vec::new()),
		async move |session, _| body(session).await,
	)
}

pub(crate) fn real_session_on_own_stdio<T>(
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	real_session_on_own_stdio_on(&REAL, body)
}

pub(crate) fn real_session_on_own_stdio_on<T>(
	runner: &dyn Runner,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	run(
		Screen::OwnStdio,
		runner,
		&ScriptedInterrupt::new(Vec::new()),
		async move |session, _| body(session).await,
	)
}

pub(crate) fn real_session_interrupted<T>(
	interrupt_list: Vec<(Duration, Interrupt)>,
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	run(
		Screen::Pipe,
		&REAL,
		&ScriptedInterrupt::new(interrupt_list),
		async move |session, _| body(session).await,
	)
}

pub(crate) fn real_interactive_session<T>(
	time: Time,
	size: SizeHandle,
	body: impl AsyncFnOnce(&Session<'_>, &mut UserTerminal) -> T,
) -> InteractiveRun<T> {
	real_interactive_session_on(&REAL, time, size, body)
}

pub(crate) fn real_interactive_session_on<T>(
	runner: &dyn Runner,
	time: Time,
	size: SizeHandle,
	body: impl AsyncFnOnce(&Session<'_>, &mut UserTerminal) -> T,
) -> InteractiveRun<T> {
	interactive(
		runner,
		time,
		size,
		false,
		in_foreground(),
		async |session, user, _, _| body(session, user).await,
	)
}

pub(crate) fn real_interactive_session_in<T>(
	foreground: Box<dyn Fn() -> bool>,
	body: impl AsyncFnOnce(&Session<'_>, &mut UserTerminal) -> T,
) -> InteractiveRun<T> {
	interactive(
		&REAL,
		Time::Real,
		live_size(),
		false,
		foreground,
		async |session, user, _, _| body(session, user).await,
	)
}

fn in_foreground() -> Box<dyn Fn() -> bool> {
	Box::new(|| true)
}

pub(crate) fn real_interactive_session_with_keyboard<T>(
	body: impl AsyncFnOnce(&Session<'_>, &mut UserTerminal, Option<UserTerminal>) -> T,
) -> InteractiveRun<T> {
	interactive(
		&REAL,
		Time::Real,
		live_size(),
		true,
		in_foreground(),
		async |session, user, keyboard, _| body(session, user, keyboard).await,
	)
}

pub(crate) fn real_interactive_session_probing_stdout<T>(
	body: impl AsyncFnOnce(&Session<'_>, &mut UserTerminal, &OwnedFd) -> T,
) -> InteractiveRun<T> {
	interactive(
		&REAL,
		Time::Real,
		live_size(),
		false,
		in_foreground(),
		async |session, user, _, stdout| body(session, user, stdout).await,
	)
}

fn interactive<T>(
	runner: &dyn Runner,
	time: Time,
	size: SizeHandle,
	separate_keyboard: bool,
	foreground: Box<dyn Fn() -> bool>,
	body: impl AsyncFnOnce(&Session<'_>, &mut UserTerminal, Option<UserTerminal>, &OwnedFd) -> T,
) -> InteractiveRun<T> {
	let runtime = Builder::new_current_thread()
		.enable_all()
		.start_paused(matches!(time, Time::Paused))
		.build()
		.unwrap();
	let _entered = runtime.enter();
	let initial = size.get().expect("an interactive session needs a size");
	let (user, slave) = UserTerminal::open(initial).unwrap();
	let (keyboard, input) = if separate_keyboard {
		let (keyboard, input) = UserTerminal::open(initial).unwrap();
		(Some(keyboard), input)
	} else {
		(None, slave.try_clone().unwrap())
	};
	let stdout = slave.try_clone().unwrap();
	let console = Console {
		input: TerminalInput::interactive(input, true, false, foreground),
		mode: TTY,
		on_terminal: true,
		size: Some(initial),
		stdio: polling_stdio(
			Box::new(File::from(slave.try_clone().unwrap())),
			Box::new(File::from(slave)),
			terminal(Some(initial)),
			size,
		),
	};
	let run = run_in(
		&runtime,
		console,
		runner,
		&ScriptedInterrupt::new(Vec::new()),
		async move |session, _| {
			let mut typing = user;
			let value = body(session, &mut typing, keyboard, &stdout).await;
			let reading = tokio::spawn(async move {
				let read = typing.read_until(|_| false).await;
				read.map(|()| typing)
			});
			(value, reading)
		},
	);
	let (real_run, reading) = run.split();
	let finished_user = runtime.block_on(reading).unwrap().unwrap();
	InteractiveRun {
		cooked: finished_user.is_cooked().unwrap(),
		run: real_run,
		screen: finished_user.screen().to_vec(),
	}
}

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

fn run<T>(
	screen: Screen,
	runner: &dyn Runner,
	signal_source: &dyn SignalSource,
	body: impl AsyncFnOnce(&Session<'_>, &Path) -> T,
) -> RealRun<T> {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	run_in(&runtime, console(screen), runner, signal_source, body)
}

fn run_in<T>(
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

fn console(screen: Screen) -> Console {
	match screen {
		Screen::Pipe => sink_console(Terminal::default(), false, None),
		Screen::OwnStdio => Console {
			input: None,
			mode: PLAIN,
			on_terminal: false,
			size: None,
			stdio: Stdio::process(&UiEnv::default()),
		},
		Screen::Terminal(size) => sink_console(terminal(size), true, size),
		Screen::Live(size) => {
			let initial = size.get();
			Console {
				input: None,
				mode: TTY,
				on_terminal: true,
				size: initial,
				stdio: captured_polling(terminal(initial), size).stdio,
			}
		}
	}
}

fn sink_console(terminal: Terminal, on_terminal: bool, size: Option<TerminalSize>) -> Console {
	Console {
		input: None,
		mode: PLAIN,
		on_terminal,
		size,
		stdio: Stdio::new(Box::new(io::sink()), Box::new(io::sink()), terminal),
	}
}

const fn terminal(size: Option<TerminalSize>) -> Terminal {
	Terminal {
		is_terminal: true,
		stderr_is_terminal: true,
		size,
	}
}

pub(crate) fn bash(script: &str) -> Program {
	Program::new("bash", "/").arg_list(["-c", script])
}

pub(crate) fn output_list(record_list: &[Record]) -> Vec<(Stream, ChildLine)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskOutput { line, stream } = record.event.clone() {
				Some((stream, line))
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn partial_list(record_list: &[Record]) -> Vec<(Stream, ChildLine)> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskPartial { line, stream } = record.event.clone() {
				Some((stream, line))
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn started_env_list(record_list: &[Record]) -> Vec<Vec<EnvOverride>> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskStarted {
				command: _command,
				invocation: Some(invocation),
				label: _label,
				transform: _transform,
			} = record.event.clone()
			{
				Some(invocation.env)
			} else {
				None
			}
		})
		.collect()
}

pub(crate) fn finished_with(
	record_list: &[Record],
	wanted_outcome: TaskOutcome,
	wanted_exit: ChildExit,
) -> bool {
	record_list.iter().any(|record| {
		if let Event::TaskFinished {
			duration_ms: _duration_ms,
			exit: Some(exit),
			outcome,
		} = record.event.clone()
		{
			outcome == wanted_outcome && exit == wanted_exit
		} else {
			false
		}
	})
}

pub(crate) fn finished_any(record_list: &[Record]) -> bool {
	record_list.iter().any(|record| {
		matches!(
			record.event.clone(),
			Event::TaskFinished {
				duration_ms: _duration_ms,
				exit: _exit,
				outcome: _outcome,
			}
		)
	})
}

pub(crate) fn run_task_debug_list(record_list: &[Record]) -> Vec<String> {
	debug_list(record_list)
		.into_iter()
		.filter(|entry| entry.0 == "proc::session::drive")
		.map(|(_, message)| message)
		.collect()
}

pub(crate) fn program_on_path(name: &str) -> PathBuf {
	let path = env::var_os("PATH").unwrap_or_default();
	env::split_paths(&path)
		.map(|dir| dir.join(name))
		.find(|candidate| candidate.is_file())
		.ok_or_else(|| format!("{name} is not on PATH"))
		.unwrap()
}
