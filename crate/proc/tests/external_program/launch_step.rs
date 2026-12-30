use std::env;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::PathBuf;

use proc::{End, LaunchEnd, LaunchStep, OwnLauncher, SpawnErrorKind};
use rustix::process::{getpid, getsid};
use ui::{ChildExit, Prose, label, prose, resource};

use crate::real_session::{bash, real_session};

const LAUNCHER: OwnLauncher = OwnLauncher::new(&["launch-child"]);
const STEP_ENV: &str = "LAUNCH_STEP_FILE";
const COMMAND: &str = r#"read -r step <"$LAUNCH_STEP_FILE"; echo "command after the step $step""#;
const BASH: [&str; 3] = ["bash", "-c", COMMAND];
const INNER_SCRIPT: &str = "\"$@\"\nexit $?";
const ONE_PASSED: &str = "test result: ok. 1 passed;";
const TOLD: &str = r#"leading=true ["a b", "--"]"#;

struct RefusedStep;

impl LaunchStep for RefusedStep {
	fn before_command(&mut self, _word_list: &[OsString]) -> Result<(), Prose> {
		Err(prose!("no tracer"))
	}
}

struct WritingStep {
	file: PathBuf,
	told: String,
}

impl LaunchStep for WritingStep {
	fn before_command(&mut self, word_list: &[OsString]) -> Result<(), Prose> {
		let is_leader = getsid(None) == Ok(getpid());
		self.told = format!("leading={is_leader} {word_list:?}");
		fs::write(&self.file, format!("{told}\n", told = self.told))
			.map_err(|error| prose!("cannot write: {}", resource::io_error(&error)))
	}

	fn command_not_started(&mut self, error: &io::Error) {
		let told = format!("{told} {kind:?}", told = self.told, kind = error.kind());
		fs::write(&self.file, told).unwrap();
	}
}

fn become_command_after(command: &[&str], step: impl LaunchStep) -> LaunchEnd {
	let argument_list: Vec<OsString> = [
		"demo",
		"launch-child",
		"--word",
		"a b",
		"--word",
		"--",
		"--",
	]
	.iter()
	.chain(command)
	.map(OsString::from)
	.collect();
	LAUNCHER
		.enter(&argument_list)
		.unwrap()
		.become_command_after(step)
}

fn writing_step(file: OsString) -> WritingStep {
	WritingStep {
		file: file.into(),
		told: String::new(),
	}
}

#[test]
#[ignore = "child of step_runs_in_the_new_session_before_the_command, which its command replaces"]
fn command_after_a_step() {
	let Some(step_file) = env::var_os(STEP_ENV) else {
		return;
	};
	let launch_end = become_command_after(&BASH, writing_step(step_file));
	panic!("{launch_end:?}");
}

#[test]
#[ignore = "child of refused_step_never_becomes_the_command, which is no session leader"]
fn command_after_a_refused_step() {
	if env::var_os(STEP_ENV).is_none() {
		return;
	}
	assert_eq!(
		become_command_after(&BASH, RefusedStep),
		LaunchEnd {
			end: End::SpawnFailed(SpawnErrorKind::Other),
			refusal: Some(prose!("no tracer")),
		}
	);
}

#[test]
#[ignore = "child of missing_command_is_refused_after_the_step, which is no session leader"]
fn missing_command_after_a_step() {
	let Some(step_file) = env::var_os(STEP_ENV) else {
		return;
	};
	let launch_end =
		become_command_after(&["demo-no-such-program"], writing_step(step_file.clone()));
	assert_eq!(launch_end.end, End::SpawnFailed(SpawnErrorKind::NotFound));
	assert!(launch_end.refusal.is_some());
	assert_eq!(
		fs::read_to_string(step_file).unwrap(),
		format!("{TOLD} NotFound")
	);
}

fn output_of(inner_test: &str) -> String {
	let tmp = tempfile::tempdir().unwrap();
	let program = bash(INNER_SCRIPT)
		.arg("bash")
		.arg(env::current_exe().unwrap())
		.arg_list(["--exact", inner_test, "--ignored", "--nocapture"])
		.env(STEP_ENV, tmp.path().join("step"))
		.capture_stdout();
	let run = real_session(async |session| session.run(label!("inner"), None, program).await);
	let finished = run.value.unwrap();
	let output = String::from_utf8_lossy(&finished.stdout).into_owned();
	assert_eq!(
		finished.end,
		End::Exited(Some(ChildExit::Code(0))),
		"{output}"
	);
	output
}

#[test]
fn step_runs_in_the_new_session_before_the_command() {
	let output = output_of("launch_step::command_after_a_step");
	assert!(
		output.contains(&format!("command after the step {TOLD}")),
		"{output}"
	);
	assert!(!output.contains(ONE_PASSED), "{output}");
}

#[test]
fn refused_step_never_becomes_the_command() {
	let output = output_of("launch_step::command_after_a_refused_step");
	assert!(output.contains(ONE_PASSED), "{output}");
	assert!(!output.contains("command after"), "{output}");
}

#[test]
fn missing_command_is_refused_after_the_step() {
	let output = output_of("launch_step::missing_command_after_a_step");
	assert!(output.contains(ONE_PASSED), "{output}");
}
