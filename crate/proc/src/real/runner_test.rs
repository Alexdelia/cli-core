use std::io;

use ui::TerminalSize;

use super::pty_pair::{OutputProcessing, PtyPair};
use super::runner::spawn_child;
use crate::program::{Program, UninheritedEnv};
use crate::runner::SpawnErrorKind;

fn refuse_pty(_size: Option<TerminalSize>, _processing: OutputProcessing) -> io::Result<PtyPair> {
	Err(io::Error::from(io::ErrorKind::PermissionDenied))
}

#[test]
fn passthrough_program_without_a_pty_is_refused() {
	let program = Program::new("echo", "/")
		.passthrough()
		.on_terminal(true)
		.interactive(true);
	let refusal = spawn_child(&program, UninheritedEnv::NONE, None, refuse_pty)
		.err()
		.map(|error| (error.kind, error.source.kind()));
	assert_eq!(
		refusal,
		Some((SpawnErrorKind::Other, io::ErrorKind::PermissionDenied))
	);
}
