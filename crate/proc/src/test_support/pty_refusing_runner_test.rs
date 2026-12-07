use std::path::Path;

use clock::SystemClock;

use super::pty_refusing_runner::PtyRefusingRunner;
use super::terminal_program::terminal_program;
use crate::program::{Program, UninheritedEnv};
use crate::runner::{Runner as _, SpawnErrorKind};

#[test]
fn checks_a_directory_like_the_real_runner() {
	let runner = PtyRefusingRunner::default();
	runner.check_directory(Path::new("/")).unwrap();
	assert!(
		runner
			.check_directory(Path::new("/demo-no-such-directory"))
			.is_err()
	);
}

#[test]
fn refused_pty_reports_a_missing_program_from_the_pipe_spawn() {
	let clock = SystemClock::start();
	let program = terminal_program(Program::new("demo-no-such-program", "/"));
	let runner = PtyRefusingRunner::new(UninheritedEnv::new(&["DEMO_SECRET"]));
	let error = runner.spawn(&program, None, &clock).err().unwrap();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}
