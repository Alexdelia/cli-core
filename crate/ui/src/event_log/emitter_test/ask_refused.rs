use std::io;

use clock::Clock as _;

use super::ask::{
	COL_COUNT, PROMPT, ROW_COUNT, answering, drawn_on_one_screen, info_list, question,
};
use crate::ask::AskError;
use crate::event::{Event, TaskId};
use crate::event_log::EventLog;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{clock, header};
use crate::test_support::failing_writer::failing_event_opener;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;
use crate::test_support::scripted_prompter::ScriptedAnswer;
use crate::{label, resource};

#[test]
fn ask_without_prompter_records_nothing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(None);
	let clock = clock();
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let confirmed = log.confirm(clock.now(), &question(), &|| false).unwrap();
	assert_eq!(format!("{confirmed:?}"), "Err(NoTerminal)");
	let picked = log.pick(clock.now(), &question(), &|| false).unwrap();
	assert_eq!(format!("{picked:?}"), "Err(NoTerminal)");
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(info_list(&run_dir), Vec::<Event>::new());
}

#[test]
fn ask_without_prompter_writes_nothing_in_tty() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(Some((ROW_COUNT, COL_COUNT)));
	let out = live.out.clone();
	let clock = clock();
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		TTY,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	log.task(clock.now(), TaskId(0), task_start(label!("build")))
		.unwrap();
	log.flush().unwrap();
	let before = out.text().unwrap();
	let answer = log.confirm(clock.now(), &question(), &|| false).unwrap();
	assert_eq!(format!("{answer:?}"), "Err(NoTerminal)");
	log.flush().unwrap();
	assert_eq!(out.text().unwrap(), before);
}

#[test]
fn stopped_prompt_records_nothing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = answering(None, Vec::new());
	let clock = clock();
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let answer = log.confirm(clock.now(), &question(), &|| false).unwrap();
	assert!(
		matches!(&answer, Err(AskError::Io(error)) if error.kind() == io::ErrorKind::UnexpectedEof),
		"{answer:?}"
	);
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(info_list(&run_dir), Vec::<Event>::new());
}

#[test]
fn ask_on_a_broken_log_fails_without_prompt() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = drawn_on_one_screen(vec![ScriptedAnswer::Confirm(true)]);
	let clock = clock();
	let mut log = EventLog::open_with(
		&mut live.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		&failing_event_opener(1),
	)
	.unwrap();
	log.info(clock.now(), None, vec![resource::label(label!("held"))])
		.unwrap();
	let confirmed = log.confirm(clock.now(), &question(), &|| false);
	assert_eq!(
		confirmed.unwrap_err().to_string(),
		"cannot append to the event log: no storage space"
	);
	let picked = log.pick(clock.now(), &question(), &|| false);
	assert_eq!(
		picked.unwrap_err().to_string(),
		"cannot append to the event log: no storage space"
	);
	drop(log);
	let out = live.out.text().unwrap();
	assert!(!out.contains(PROMPT), "{out:?}");
}
