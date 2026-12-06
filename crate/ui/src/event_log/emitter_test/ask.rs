use std::num::NonZeroU16;
use std::path::Path;

use clock::Clock as _;

use crate::event::{Event, Stream, TaskId};
use crate::event_log::{EventLog, render_run};
use crate::fragment::Fragment;
use crate::resource::word;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::{Captured, captured};
use crate::test_support::drawing_prompter::DrawingPrompter;
use crate::test_support::emit_input::{clock, header, line};
use crate::test_support::failing_writer::failing_event_opener;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::private_root::private_root;
use crate::test_support::recorded::event_list;
use crate::test_support::run_input::task_start;
use crate::test_support::screen::{SCROLLBACK_ROW_COUNT, history};
use crate::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use crate::{Label, label, resource};

pub(super) const ROW_COUNT: u16 = 10;
pub(super) const COL_COUNT: u16 = 80;
pub(super) const PROMPT: &str = "[y/N]";
const OVERSIZED_LABEL_LEN: usize = 1 << 20;
const TTY_PROMPT: &str = "[\x1b[32m\x1b[1my\x1b[0m/\x1b[31m\x1b[1mN\x1b[0m]";

pub(super) fn question() -> Vec<Fragment> {
	vec![resource::label(label!("clean")), resource::size(1536)]
}

fn answered(word: Fragment) -> Vec<Fragment> {
	let mut expected = question();
	expected.push(word);
	expected
}

pub(super) fn answering(size: Option<(u16, u16)>, answer_list: Vec<ScriptedAnswer>) -> Captured {
	let captured = captured(size);
	Captured {
		stdio: captured
			.stdio
			.with_prompter(Box::new(ScriptedPrompter::new(answer_list))),
		..captured
	}
}

pub(super) fn drawn_on_one_screen(answer_list: Vec<ScriptedAnswer>) -> Captured {
	let captured = captured(Some((ROW_COUNT, COL_COUNT)));
	let prompter = DrawingPrompter::new(Box::new(captured.out.clone()), answer_list);
	Captured {
		stdio: captured.stdio.with_prompter(Box::new(prompter)),
		..captured
	}
}

pub(super) fn screen(text: &str) -> Vec<String> {
	let mut parser = vt100::Parser::new(
		NonZeroU16::new(ROW_COUNT).unwrap(),
		NonZeroU16::new(COL_COUNT).unwrap(),
		SCROLLBACK_ROW_COUNT,
	);
	parser.process(text.as_bytes());
	history(&mut parser)
}

pub(super) fn info_list(run_dir: &Path) -> Vec<Event> {
	event_list(run_dir)
		.unwrap()
		.into_iter()
		.filter(|event| matches!(event, Event::Info(_)))
		.collect()
}

#[test]
fn confirm_records_question_and_answer() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = answering(
		Some((ROW_COUNT, COL_COUNT)),
		vec![ScriptedAnswer::Confirm(true)],
	);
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
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), build, Stream::Stdout, line("compiling"))
		.unwrap();
	assert!(
		log.confirm(clock.now(), &question(), &|| false)
			.unwrap()
			.unwrap()
	);
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(
		info_list(&run_dir),
		[Event::Info(answered(resource::label(label!("yes"))))]
	);
	let row_list = screen(&live.out.text().unwrap());
	assert!(
		row_list.contains(&"INFO clean 1.5KiB yes".to_owned()),
		"{row_list:?}"
	);
}

#[test]
fn confirm_no_records_no() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = answering(None, vec![ScriptedAnswer::Confirm(false)]);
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
	assert!(
		!log.confirm(clock.now(), &question(), &|| false)
			.unwrap()
			.unwrap()
	);
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(
		info_list(&run_dir),
		[Event::Info(answered(resource::label(label!("no"))))]
	);
}

#[test]
fn interrupted_confirm_records_cancelled() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = answering(None, vec![ScriptedAnswer::Interrupt]);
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
	let answer = log.confirm(clock.now(), &question(), &|| true).unwrap();
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	assert_eq!(
		info_list(&run_dir),
		[Event::Info(answered(word::cancelled()))]
	);
}

#[test]
fn interrupted_prompt_leaves_only_the_cancelled_row() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = drawn_on_one_screen(vec![ScriptedAnswer::Interrupt]);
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
	let answer = log.confirm(clock.now(), &question(), &|| false).unwrap();
	assert_eq!(format!("{answer:?}"), "Err(Interrupted)");
	log.info(clock.now(), None, vec![resource::label(label!("after"))])
		.unwrap();
	drop(log);
	let live_text = live.out.text().unwrap();
	assert!(live_text.contains(TTY_PROMPT), "{live_text:?}");
	let row_list = screen(&live_text);
	assert!(
		row_list.iter().all(|row| !row.contains(PROMPT)),
		"{row_list:?}"
	);
	assert!(
		row_list.contains(&"INFO clean 1.5KiB cancelled".to_owned()),
		"{row_list:?}"
	);
	assert!(row_list.contains(&"INFO after".to_owned()), "{row_list:?}");
}

#[test]
fn failed_answer_record_is_a_log_error() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = answering(None, vec![ScriptedAnswer::Confirm(true)]);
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
	let oversized = Label::parse(&"x".repeat(OVERSIZED_LABEL_LEN)).unwrap();
	let error = log
		.confirm(clock.now(), &[resource::label(oversized)], &|| false)
		.unwrap_err();
	assert_eq!(
		error.to_string(),
		"cannot append to the event log: no storage space"
	);
}

#[test]
fn replay_shows_the_answer_not_the_prompt() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = drawn_on_one_screen(vec![ScriptedAnswer::Confirm(true)]);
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
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	assert!(
		log.confirm(clock.now(), &question(), &|| false)
			.unwrap()
			.unwrap()
	);
	let run_dir = log.run_dir().to_path_buf();
	let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	let live_text = live.out.text().unwrap();
	assert!(live_text.contains(TTY_PROMPT), "{live_text:?}");
	let mut replay = captured(Some((ROW_COUNT, COL_COUNT)));
	render_run(&run_dir, &mut replay.stdio, TTY, false, &|| false).unwrap();
	let replay_text = replay.out.text().unwrap();
	assert!(!replay_text.contains(PROMPT), "{replay_text:?}");
	assert!(!replay_text.contains(TTY_PROMPT), "{replay_text:?}");
	let replay_row_list = screen(&replay_text);
	assert!(
		replay_row_list.contains(&"INFO clean 1.5KiB yes".to_owned()),
		"{replay_row_list:?}"
	);
	assert_eq!(replay_row_list, screen(&live_text));
}
