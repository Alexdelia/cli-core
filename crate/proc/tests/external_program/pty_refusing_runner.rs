use clock::SystemClock;
use proc::test_support::pty_refusing_runner::PtyRefusingRunner;
use proc::test_support::terminal_program::terminal_program;
use proc::{ChildEvent, Program, Runner as _};
use ui::{ChildExit, ChildLine, Stream};

use crate::real_session::current_thread_runtime;
use crate::uninherited_env::{listed_name, probed_line_list};

#[test]
fn refused_pty_spawns_on_pipes() {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let program = terminal_program(Program::new("echo", "/").arg("piped"));
	let mut child = PtyRefusingRunner::default()
		.spawn(&program, None, &clock)
		.unwrap();
	let event_list = runtime.block_on(async {
		let mut event_list = Vec::new();
		while let Some(event) = child.next().await {
			event_list.push(event);
		}
		event_list
	});
	assert!(event_list.iter().any(|event| matches!(
		event,
		ChildEvent::Chunk(chunk) if chunk.stream == Stream::Stdout
	)));
	assert_eq!(
		event_list.last(),
		Some(&ChildEvent::Exited(Some(ChildExit::Code(0))))
	);
}

#[test]
fn refusing_runner_drops_a_listed_name_the_parent_has() {
	assert_eq!(
		probed_line_list(&PtyRefusingRunner::new(listed_name())),
		vec![ChildLine::new("home:unset")]
	);
}
