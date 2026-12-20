use std::fs::File;
use std::os::fd::OwnedFd;

use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use proc::test_support::user_terminal::UserTerminal;
use proc::{Runner, Session, TerminalInput};
use tokio::runtime::Builder;
use ui::test_support::polling_stdio::polling_stdio;
use ui::test_support::preset_mode::TTY;
use ui::test_support::size_handle::SizeHandle;

use super::console::{Console, terminal};
use super::real_run::{InteractiveRun, Time};
use super::run::run_in;
use super::session_entry::{REAL, live_size};

pub(super) fn in_foreground() -> Box<dyn Fn() -> bool> {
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

pub(super) fn interactive<T>(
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
