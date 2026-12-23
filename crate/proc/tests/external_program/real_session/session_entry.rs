use std::path::Path;
use std::time::Duration;

use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::test_support::user_terminal::UserTerminal;
use proc::{Interrupt, ProcessSignal, Real, Runner, Session, UninheritedEnv};
use tokio::runtime::{Builder, Runtime};
use ui::TerminalSize;
use ui::test_support::size_handle::SizeHandle;

use super::console::{Screen, console};
use super::interactive::{in_foreground, interactive};
use super::real_run::{InteractiveRun, RealRun, Time};
use super::run::{run, run_in};

pub(crate) const REAL: Real = Real::new(UninheritedEnv::NONE);

const LIVE_SIZE: TerminalSize = TerminalSize { rows: 24, cols: 80 };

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

pub(crate) fn real_session_on_paused_time<T>(
	body: impl AsyncFnOnce(&Session<'_>) -> T,
) -> RealRun<T> {
	let runtime = Builder::new_current_thread()
		.enable_all()
		.start_paused(true)
		.build()
		.unwrap();
	let _entered = runtime.enter();
	run_in(
		&runtime,
		console(Screen::Pipe),
		&REAL,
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
