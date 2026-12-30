use crate::session_run::session_exit;
use crate::test_support::sandbox::Sandbox;
use crate::test_support::session_run_call::{BODY_EXIT, run_adjusted, run_default};
use crate::{Context, Exit, session_run};
use proc::test_support::refused_interrupt::RefusedInterrupt;
use proc::{Interrupt, SessionEnd};
use std::io;
use std::time::Duration;
use ui::test_support::captured::closed_stdout;
use ui::test_support::failing_writer::FailingWriter;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{OutputOption, Stdio, TaskOutcome, Terminal, label, resource};

fn end(value: Exit, outcome: TaskOutcome, interrupt: Option<Interrupt>) -> SessionEnd<Exit> {
	SessionEnd {
		value,
		outcome,
		interrupt,
	}
}

fn run_failing(
	sandbox: &Sandbox,
	adjust: fn(Context<'_>) -> Context<'_>,
) -> (Exit, String, String) {
	run_adjusted(sandbox, &sandbox.run_setting, BODY_EXIT, adjust)
}

#[test]
fn interrupt_exit_is_128_plus_its_signal() {
	let interrupted = Some(Interrupt::Interrupt);
	assert_eq!(
		session_exit(&end(Exit::Code(3), TaskOutcome::Failed, interrupted)),
		Exit::Code(130)
	);
	assert_eq!(
		session_exit(&end(
			Exit::Ok,
			TaskOutcome::Passed,
			Some(Interrupt::Terminate)
		)),
		Exit::Code(143)
	);
}

#[test]
fn failed_release_after_an_ok_body_is_os_error() {
	assert_eq!(
		session_exit(&end(Exit::Ok, TaskOutcome::Failed, None)),
		Exit::OsError
	);
}

#[test]
fn body_exit_is_kept_otherwise() {
	assert_eq!(
		session_exit(&end(Exit::Code(3), TaskOutcome::Failed, None)),
		Exit::Code(3)
	);
	assert_eq!(
		session_exit(&end(Exit::Ok, TaskOutcome::Passed, None)),
		Exit::Ok
	);
}

#[test]
fn body_exit_passes_through_a_clean_session() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_default(&sandbox);
	assert_eq!(exit, Exit::Code(5));
	assert!(err.is_empty(), "{err}");
}

#[test]
fn ok_body_keeps_the_session_ok() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_adjusted(&sandbox, &sandbox.run_setting, Exit::Ok, |context| context);
	assert_eq!(exit, Exit::Ok);
	assert!(err.is_empty(), "{err}");
}

#[test]
fn runtime_failure_is_os_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, out, err) = run_failing(&sandbox, |context| Context {
		runtime: || Err(io::Error::from(io::ErrorKind::OutOfMemory)),
		..context
	});
	assert_eq!(exit, Exit::OsError);
	assert_eq!(out, "");
	assert_eq!(err.lines().count(), 1, "{err}");
	assert!(err.contains("cannot start the runtime"), "{err}");
	assert!(!sandbox.app_root().exists());
}

#[test]
fn listen_failure_is_os_error() {
	let sandbox = Sandbox::new().unwrap();
	let (exit, _, err) = run_failing(&sandbox, |context| Context {
		signal_source: &RefusedInterrupt,
		..context
	});
	assert_eq!(exit, Exit::OsError);
	assert!(err.contains("cannot listen for signals"), "{err}");
}

#[test]
fn run_goes_on_without_a_log_in_an_unwritable_tmpdir() {
	let blocker = tempfile::NamedTempFile::new().unwrap();
	let sandbox = Sandbox::new().unwrap().with_tmpdir(blocker.path());
	let (exit, _, err) = run_default(&sandbox);
	assert_eq!(exit, BODY_EXIT);
	assert_eq!(err.lines().count(), 1, "{err}");
	assert!(err.contains("the run goes on without it"), "{err}");
}

#[test]
fn output_on_a_full_disk_is_told() {
	let sandbox = Sandbox::new().unwrap();
	let err = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(err.clone()),
		Terminal::default(),
	);
	let exit = session_run(
		sandbox.context(&mut stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		async |session| {
			session.info(None, vec![resource::label(label!("demo"))]);
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::IoError);
	assert_eq!(
		err.text().unwrap(),
		"error: cannot write output: no storage space\n"
	);
}

#[test]
fn log_failure_wins_over_an_interrupt() {
	let sandbox = Sandbox::new()
		.unwrap()
		.interrupted(vec![(Duration::ZERO, Interrupt::Interrupt)]);
	let (mut stdio, err) = closed_stdout();
	let exit = session_run(
		sandbox.context(&mut stdio),
		label!("exec"),
		&[],
		OutputOption::default(),
		async |session| {
			session.info(None, vec![resource::label(label!("demo"))]);
			Exit::Ok
		},
	);
	assert_eq!(exit, Exit::IoError);
	assert_eq!(err.text().unwrap(), "");
}
