#![cfg(feature = "report")]

use std::fs;
use std::time::Duration;

use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;
use proc::{Interrupt, LocalFuture, Program, Session};
use ui::test_support::captured::{captured, closed_stdout};
use ui::{
	AskError, ChildExit, OutputOption, ReportConfig, ReportHeartbeat, ReportOutcome, ReportStream,
	Stdio, Stream, label, resource,
};

use crate::test_support::sandbox::Sandbox;
use crate::{Context, Exit, report_session_run};

const SECOND: Duration = Duration::from_secs(1);

fn silent() -> ReportConfig {
	ReportConfig {
		stream: ReportStream::Silent,
		verbose: true,
		..ReportConfig::default()
	}
}

fn beating() -> ReportConfig {
	ReportConfig {
		heartbeat: Some(ReportHeartbeat {
			after: SECOND.saturating_mul(20),
			every: SECOND.saturating_mul(60),
		}),
		..ReportConfig::default()
	}
}

fn reported(
	sandbox: &Sandbox,
	stdio: &mut Stdio,
	config: ReportConfig,
	body: impl AsyncFnOnce(&Session<'_>) -> Exit,
) -> Exit {
	let child = ScriptedChild::default()
		.chunk(SECOND, Stream::Stdout, &["built"])
		.exit(SECOND.saturating_mul(2), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["tool"], child);
	let context = Context {
		runner: &runner,
		..sandbox.context(stdio)
	};
	report_session_run(
		context,
		label!("check"),
		&[],
		OutputOption::default(),
		config,
		body,
	)
}

fn failed_row<'session>(session: &'session Session<'_>) -> LocalFuture<'session, Exit> {
	Box::pin(async move {
		let row = session.report_row(label!("typos")).unwrap();
		row.started();
		let tool = Program::new("tool", "/");
		let _tool = session.run(label!("tool"), None, tool).await;
		row.finished(ReportOutcome::Failed, SECOND);
		Exit::Unavailable
	})
}

fn endless_row<'session>(session: &'session Session<'_>) -> LocalFuture<'session, Exit> {
	Box::pin(async move {
		let row = session.report_row(label!("coverage")).unwrap();
		row.started();
		session.cancelled().await;
		drop(row);
		Exit::Ok
	})
}

fn run_log(sandbox: &Sandbox) -> String {
	fs::read_to_string(sandbox.latest_run().join("run.log")).unwrap()
}

#[test]
fn silent_run_keeps_its_verdict_and_log_on_every_console() {
	for size in [None, Some((8, 60))] {
		let sandbox = Sandbox::new().unwrap();
		let mut console = captured(size);
		let exit = reported(&sandbox, &mut console.stdio, silent(), failed_row);
		assert_eq!(exit, Exit::Unavailable);
		assert_eq!(console.out.text().unwrap(), "");
		assert_eq!(console.err.text().unwrap(), "");
		assert!(run_log(&sandbox).contains("KO typos 1s"));
	}
	let sandbox = Sandbox::new().unwrap();
	let (mut stdio, err) = closed_stdout();
	let exit = reported(&sandbox, &mut stdio, silent(), failed_row);
	assert_eq!(exit, Exit::Unavailable);
	assert_eq!(err.text().unwrap(), "");
}

#[test]
fn interrupted_silent_run_stays_silent() {
	for size in [None, Some((8, 60))] {
		let sandbox = Sandbox::new()
			.unwrap()
			.interrupted(vec![(SECOND, Interrupt::Interrupt)]);
		let mut console = captured(size);
		let exit = reported(&sandbox, &mut console.stdio, silent(), endless_row);
		assert_eq!(exit, Exit::Code(130));
		assert_eq!(console.out.text().unwrap(), "");
		assert_eq!(console.err.text().unwrap(), "");
		assert!(run_log(&sandbox).contains("KO"));
	}
}

#[test]
fn silent_session_refuses_a_prompt_without_drawing_it() {
	let sandbox = Sandbox::new().unwrap();
	let mut console = captured(Some((8, 60)));
	let exit = reported(&sandbox, &mut console.stdio, silent(), async |session| {
		let question = vec![resource::label(label!("typos"))];
		let answer = session.confirm(question).await;
		assert!(matches!(answer, Err(AskError::NoTerminal)));
		Exit::Ok
	});
	assert_eq!(exit, Exit::Ok);
	assert_eq!(console.out.text().unwrap(), "");
	assert_eq!(console.err.text().unwrap(), "");
}

#[test]
fn quiet_session_beats_on_a_pipe_until_it_is_interrupted() {
	let sandbox = Sandbox::new()
		.unwrap()
		.interrupted(vec![(SECOND.saturating_mul(100), Interrupt::Interrupt)]);
	let mut console = captured(None);
	let exit = reported(&sandbox, &mut console.stdio, beating(), endless_row);
	assert_eq!(exit, Exit::Code(130));
	let out = console.out.text().unwrap();
	assert!(
		out.starts_with("RUN coverage 20s\nRUN coverage 1m 20s\n"),
		"{out}"
	);
	assert_eq!(out.matches("RUN").count(), 2, "{out}");
	assert!(!run_log(&sandbox).contains("RUN"));
}

#[test]
fn session_without_a_running_row_never_beats() {
	let sandbox = Sandbox::new().unwrap();
	let mut console = captured(None);
	let exit = reported(&sandbox, &mut console.stdio, beating(), async |session| {
		let row = session.report_row(label!("typos")).unwrap();
		row.waiting();
		session.clock().sleep(SECOND.saturating_mul(300)).await;
		row.finished(ReportOutcome::Passed, SECOND);
		Exit::Ok
	});
	assert_eq!(exit, Exit::Ok);
	assert_eq!(
		console.out.text().unwrap(),
		"OK typos 1s 000ms\nOK 1|0/1 5m 00s\n"
	);
}
