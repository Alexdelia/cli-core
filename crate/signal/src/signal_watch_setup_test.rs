use std::io;

use app::test_support::sandbox::Sandbox;
use app::{Context, Exit, session_run};
use proc::test_support::refused_interrupt::RefusedInterrupt;
use proc::test_support::scripted_interrupt::ScriptedInterrupt;
use tokio::runtime::Runtime;
use ui::test_support::captured::captured;
use ui::test_support::preset_mode::PLAIN;
use ui::{OutputOption, label};

use crate::SignalWatchSetup;
use crate::test_support::paused_watch_setup::paused_watch_setup;

fn listened(setup: &SignalWatchSetup<'_>) -> String {
	let mut captured = captured(None);
	let listened = setup.listening(&mut captured.stdio, PLAIN, |_, _| "listened");
	format!("{listened:?} {}", captured.err.text().unwrap())
}

#[test]
fn body_runs_once_listening() {
	let source = ScriptedInterrupt::new(Vec::new());
	assert_eq!(listened(&paused_watch_setup(&source)), "Ok(\"listened\") ");
}

#[test]
fn no_runtime_is_os_error() {
	let source = ScriptedInterrupt::new(Vec::new());
	let broken = SignalWatchSetup {
		runtime: || -> io::Result<Runtime> { Err(io::Error::from(io::ErrorKind::OutOfMemory)) },
		..paused_watch_setup(&source)
	};
	let listened = listened(&broken);
	assert!(
		listened.starts_with("Err(OsError) error: cannot start the runtime"),
		"{listened}"
	);
}

#[test]
fn no_signal_listener_is_os_error() {
	let listened = listened(&paused_watch_setup(&RefusedInterrupt));
	assert!(
		listened.starts_with("Err(OsError) error: cannot listen for signals"),
		"{listened}"
	);
}

#[test]
fn session_runs_while_a_watch_is_alive() {
	let sandbox = Sandbox::new().unwrap();
	let source = ScriptedInterrupt::new(Vec::new());
	let mut captured = captured(None);
	let mut context = Context {
		signal_source: &source,
		..sandbox.context(&mut captured.stdio)
	};
	let setup = SignalWatchSetup::of(&context);
	let ran = setup.context_listening(&mut context, &|_, _, exit| exit, |inner, watch| {
		let session = session_run(
			inner.reborrowed(),
			label!("demo"),
			&[],
			OutputOption::default(),
			async |_| Exit::Ok,
		);
		let after = watch.interruptible(inner.stdio, async |_, _| "after");
		(session, after)
	});
	assert_eq!(ran, Ok((Exit::Ok, Ok("after"))));
}

#[test]
fn signal_watch_setup_debug_hides_its_callbacks() {
	let source = ScriptedInterrupt::new(Vec::new());
	assert_eq!(
		format!("{:?}", paused_watch_setup(&source)),
		"SignalWatchSetup { .. }"
	);
}
