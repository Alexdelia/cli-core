use std::path::Path;

use clock::SystemClock;
use ui::{ChildExit, Stream};

use super::pty_refusing_runner::PtyRefusingRunner;
use super::terminal_program::terminal_program;
use crate::program::Program;
use crate::runner::{ChildEvent, Runner as _};

#[test]
fn checks_a_directory_like_the_real_runner() {
	PtyRefusingRunner.check_directory(Path::new("/")).unwrap();
	assert!(
		PtyRefusingRunner
			.check_directory(Path::new("/demo-no-such-directory"))
			.is_err()
	);
}

#[tokio::test]
async fn refused_pty_spawns_on_pipes() {
	let clock = SystemClock::start();
	let program = terminal_program(Program::new("echo", "/").arg("piped"));
	let mut child = PtyRefusingRunner.spawn(&program, None, &clock).unwrap();
	let mut event_list = Vec::new();
	while let Some(event) = child.next().await {
		event_list.push(event);
	}
	assert!(event_list.iter().any(|event| matches!(
		event,
		ChildEvent::Chunk(chunk) if chunk.stream == Stream::Stdout
	)));
	assert_eq!(
		event_list.last(),
		Some(&ChildEvent::Exited(Some(ChildExit::Code(0))))
	);
}
