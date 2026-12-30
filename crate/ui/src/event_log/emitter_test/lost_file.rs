use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use clock::Clock as _;

use crate::event::{Stream, TaskId, TaskOutcome};
use crate::event_log::EventLog;
use crate::label;
use crate::resource::Label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header, line, task_end};
use crate::test_support::event_name::event_name_list;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::{START, task_start};

const BUILD: TaskId = TaskId(0);
const LINT: TaskId = TaskId(1);

fn fail_task(log: &mut EventLog<'_>, id: TaskId, label: Label) {
	log.task(START, id, task_start(label)).unwrap();
	for text in ["first", "second"] {
		log.output(START, id, Stream::Stdout, line(text)).unwrap();
	}
	log.finish_task(START, id, task_end(TaskOutcome::Failed, Duration::ZERO))
		.unwrap();
}

fn refused_file(run_dir: &Path) -> String {
	format!(
		"cannot write run log in {}: Is a directory (os error 21), the run goes on without it",
		run_dir.display()
	)
}

#[test]
fn refused_task_log_is_told_once_and_every_other_log_goes_on() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	fs::create_dir_all(run_dir.join("build.log")).unwrap();
	fail_task(&mut log, BUILD, label!("build"));
	fail_task(&mut log, LINT, label!("lint"));
	let lint_log = run_dir.join("lint.log");
	assert_eq!(log.log_path(BUILD), None);
	assert_eq!(log.log_path(LINT), Some(lint_log.as_path()));
	assert!(!log.is_broken());
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let warning = format!("warning: {loss}\n", loss = refused_file(&run_dir));
	assert_eq!(captured.err.text().unwrap(), warning);
	assert_eq!(
		captured.out.text().unwrap(),
		format!(
			"build $\nbuild | first\nbuild | second\nKO build 0ms\nlint $\nlint | first\nlint | second\nlint = {lint_log}\nKO lint 0ms\nKO 0|2/2 0ms\n",
			lint_log = lint_log.display()
		)
	);
	assert_eq!(fs::read_to_string(&lint_log).unwrap(), "first\nsecond\n");
	let event_name_list = event_name_list(&run_dir);
	assert_eq!(event_name_list.last().unwrap(), "summary");
	let told_count = event_name_list
		.iter()
		.filter(|name| *name == "warn")
		.count();
	assert_eq!(told_count, 1);
}

#[test]
fn pointer_to_a_refused_task_log_is_silent() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		START,
		DEFAULT_RETENTION,
	)
	.unwrap();
	fs::create_dir_all(log.run_dir().join("build.log")).unwrap();
	fail_task(&mut log, BUILD, label!("build"));
	log.log_pointer(START, None, &label!("build")).unwrap();
	drop(log);
	assert!(!captured.out.text().unwrap().contains("build.log"));
}

#[test]
fn log_the_application_could_not_write_is_told_once() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		START,
		DEFAULT_RETENTION,
	)
	.unwrap();
	let run_dir = log.run_dir().to_path_buf();
	for kind in [io::ErrorKind::StorageFull, io::ErrorKind::PermissionDenied] {
		log.log_failed(START, &io::Error::from(kind)).unwrap();
	}
	let loss = format!(
		"cannot write run log in {}: no storage space, the run goes on without it",
		run_dir.display()
	);
	assert!(!log.is_broken());
	drop(log);
	assert_eq!(captured.err.text().unwrap(), format!("warning: {loss}\n"));
	assert_eq!(
		event_name_list(&run_dir),
		["run_started", "warn", "summary"]
	);
}

#[test]
fn cut_output_of_a_refused_task_log_says_that_it_is_cut() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut captured = captured(None);
	let mut log = EventLog::open(
		&mut captured.stdio,
		&root,
		header(),
		PLAIN,
		START,
		DEFAULT_RETENTION,
	)
	.unwrap();
	fs::create_dir_all(log.run_dir().join("build.log")).unwrap();
	log.task(START, BUILD, task_start(label!("build"))).unwrap();
	for number in 0_u32..600 {
		let text = format!("n{number}");
		log.output(START, BUILD, Stream::Stdout, line(&text))
			.unwrap();
	}
	log.finish_task(START, BUILD, task_end(TaskOutcome::Failed, Duration::ZERO))
		.unwrap();
	drop(log);
	let out = captured.out.text().unwrap();
	assert!(out.starts_with("build $\nbuild | n100\n"), "{out}");
	assert!(
		out.contains("build | n599\nbuild = 500/600\nKO build 0ms\n"),
		"{out}"
	);
}
