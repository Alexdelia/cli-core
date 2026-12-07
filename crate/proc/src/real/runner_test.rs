use std::io;
use std::path::Path;

use ui::TerminalSize;

use super::pty_pair::{OutputProcessing, PtyPair};
use super::runner::{Real, spawn_child};
use crate::program::{Program, UninheritedEnv};
use crate::runner::{Runner as _, SpawnErrorKind};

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

#[test]
fn real_runner_checks_a_directory() {
	let runner = Real::new(UninheritedEnv::NONE);
	runner.check_directory(Path::new("/")).unwrap();
	assert!(
		runner
			.check_directory(Path::new("/demo-no-such-directory"))
			.is_err()
	);
}
