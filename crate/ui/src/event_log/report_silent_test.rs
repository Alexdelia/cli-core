#![cfg(feature = "report")]

use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use clock::{Clock as _, ManualClock};

use crate::ask::AskError;
use crate::console::{Mode, Stdio, Terminal};
use crate::event::{Notice, TaskId, TaskOutcome};
use crate::event_log::{EventLog, LogError};
use crate::label;
use crate::prose;
use crate::report::{ReportConfig, ReportHeartbeat, ReportOutcome, ReportStream};
use crate::resource;
use crate::run_file_name::EVENT_FILE_NAME;
use crate::test_support::captured::{captured, failing};
use crate::test_support::emit_input::clock;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::report_log::{open_report_in, waiting_row};
use crate::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};

fn streamed(stream: ReportStream) -> ReportConfig {
	ReportConfig {
		all: true,
		heartbeat: Some(ReportHeartbeat {
			after: Duration::ZERO,
			every: Duration::ZERO,
		}),
		stream,
		verbose: true,
		..ReportConfig::default()
	}
}

fn report_row(log: &mut EventLog<'_>, clock: &ManualClock) -> Result<(), LogError> {
	let row = waiting_row(log, clock.now(), 1, label!("typos"));
	log.report_started(clock.now(), row, label!("typos"))?;
	clock.advance(Duration::from_secs(30));
	log.tick(clock.now(), None)?;
	let failing = resource::diagnostic(Some("a.rs"), Some(1), "bad");
	log.error(
		clock.now(),
		Some(TaskId(1)),
		Notice::from(prose!("{}", failing)),
	)?;
	log.warn(clock.now(), None, Notice::from(prose!("careful")))?;
	log.report_finished(
		clock.now(),
		row,
		ReportOutcome::Failed,
		Duration::from_millis(4),
	)
}

fn lent_terminal(log: &mut EventLog<'_>, clock: &ManualClock) -> Result<(), LogError> {
	log.hold_live(clock.now())?;
	log.info(clock.now(), None, vec![resource::label(label!("held"))])?;
	log.draw(b"child")?;
	log.release_live(clock.now())?;
	log.settle_live()?;
	log.hand_over(clock.now())
}

fn reported(
	stdio: &mut Stdio,
	root: &Path,
	mode: Mode,
	stream: ReportStream,
) -> Result<TaskOutcome, LogError> {
	let clock = clock();
	let mut log = open_report_in(stdio, root, mode, streamed(stream));
	report_row(&mut log, &clock)?;
	lent_terminal(&mut log, &clock)?;
	log.finish(clock.now(), clock.elapsed())
}

fn log_text(root: &Path) -> [String; 2] {
	["run.log", EVENT_FILE_NAME]
		.map(|name| fs::read_to_string(root.join("latest").join(name)).unwrap())
}

#[test]
fn silent_run_writes_its_logs_and_not_one_console_byte() {
	for (mode, size) in [(TTY, Some((8, 60))), (PLAIN, Some((8, 60))), (PLAIN, None)] {
		let text_list = [ReportStream::Silent, ReportStream::Split].map(|stream| {
			let tmp = tempfile::tempdir().unwrap();
			let root = private_root(&tmp).unwrap();
			let mut console = captured(size);
			let outcome = reported(&mut console.stdio, &root, mode, stream).unwrap();
			assert_eq!(outcome, TaskOutcome::Failed);
			let console_text = [console.out, console.err].map(|buffer| buffer.text().unwrap());
			if stream == ReportStream::Silent {
				assert_eq!(console_text, ["", ""]);
			} else {
				assert!(console_text[0].contains("KO"), "{console_text:?}");
			}
			log_text(&root)
		});
		assert!(text_list[0][0].contains("KO typos 4ms\n"), "{text_list:?}");
		assert_eq!(text_list[0], text_list[1]);
	}
}

#[test]
fn document_written_after_a_silent_run_is_all_there_is_on_stdout() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut console = captured(Some((8, 60)));
	let _outcome = reported(&mut console.stdio, &root, TTY, ReportStream::Silent).unwrap();
	console.stdio.machine().out("{}\n").unwrap();
	assert_eq!(console.out.text().unwrap(), "{}\n");
}

#[test]
fn unwritable_console_changes_nothing_for_a_silent_run() {
	let full = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(io::sink()),
		Terminal::default(),
	);
	for mut stdio in [failing(Some(0), Some(0)), full] {
		let tmp = tempfile::tempdir().unwrap();
		let root = private_root(&tmp).unwrap();
		let ended = reported(&mut stdio, &root, PLAIN, ReportStream::Silent);
		assert_eq!(ended.unwrap(), TaskOutcome::Failed);
	}
}

#[test]
fn silent_run_never_asks() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let prompter = ScriptedPrompter::new(vec![
		ScriptedAnswer::Confirm(true),
		ScriptedAnswer::Pick(Some(0)),
	]);
	let asked = prompter.asked();
	let console = captured(Some((8, 60)));
	let mut stdio = console.stdio.with_prompter(Box::new(prompter));
	let at = clock().now();
	let mut log = open_report_in(&mut stdio, &root, TTY, streamed(ReportStream::Silent));
	let item_list = [resource::label(label!("typos"))];
	let confirmed = log.confirm(at, &item_list, &|| false).unwrap();
	assert!(matches!(confirmed, Err(AskError::NoTerminal)));
	let picked = log.pick(at, &item_list, &|| false).unwrap();
	assert!(matches!(picked, Err(AskError::NoTerminal)));
	drop(log);
	assert_eq!(asked.fragment_list(), Vec::<Vec<crate::Fragment>>::new());
	assert_eq!(console.out.text().unwrap(), "");
	assert_eq!(console.err.text().unwrap(), "");
}
