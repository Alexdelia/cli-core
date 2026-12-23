use std::pin::pin;

use ui::{ChildExit, Stream, TaskOutcome, label};

use crate::test_support::keyboard_session::paused_interactive_session;
use crate::test_support::millisecond::millisecond;
use crate::test_support::passthrough_front::passthrough;
use crate::test_support::poll_once::poll_once;
use crate::test_support::raw_keyboard::{keyboard, occurrence_count};
use crate::test_support::run_task_script::exiting_at;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::program;

#[test]
fn passthrough_dropped_while_taking_the_terminal_gives_the_screen_back() {
	let runner = ScriptedRunner::default()
		.child(&["npm"], exiting_at(second(1), 0))
		.child(
			&["make"],
			ScriptedChild::default()
				.chunk(millisecond(0), Stream::Stdout, &["visible"])
				.exit(second(1), Some(ChildExit::Code(1))),
		);
	let (_master, input) = keyboard();
	let run = paused_interactive_session(&runner, input, async |session| {
		let dropped = {
			let front = pin!(session.run(label!("front"), None, passthrough()));
			poll_once(front).is_none()
		};
		let next = session
			.run(label!("next"), None, program("make"))
			.await
			.unwrap();
		(dropped, next.outcome)
	});
	assert_eq!(run.run.end.value, (true, TaskOutcome::Failed));
	assert!(occurrence_count(&run.screen, b"visible") > 0);
	assert!(occurrence_count(&run.screen, b"KO") > 0);
}
