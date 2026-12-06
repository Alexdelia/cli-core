use clock::Clock as _;

use super::ask::{COL_COUNT, ROW_COUNT, answering, info_list, screen};
use crate::ask::AskError;
use crate::event::{Event, TaskId};
use crate::event_log::EventLog;
use crate::fragment::Fragment;
use crate::label;
use crate::resource::tool::git;
use crate::resource::word;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::emit_input::{clock, header};
use crate::test_support::preset_mode::TTY;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::task_start;
use crate::test_support::scripted_prompter::ScriptedAnswer;

fn branch_list() -> Vec<Fragment> {
	vec![git::branch("demo-1"), git::branch("develop")]
}

fn picked_info(
	answer: ScriptedAnswer,
) -> (Result<Option<usize>, AskError>, Vec<Event>, Vec<String>) {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = answering(Some((ROW_COUNT, COL_COUNT)), vec![answer]);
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
	let picked = log.pick(clock.now(), &branch_list(), &|| false).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	drop(log);
	(
		picked,
		info_list(&run_dir),
		screen(&live.out.text().unwrap()),
	)
}

#[test]
fn pick_records_the_picked_item() {
	let (picked, info_list, row_list) = picked_info(ScriptedAnswer::Pick(Some(1)));
	assert_eq!(picked.unwrap(), Some(1));
	assert_eq!(info_list, [Event::Info(vec![git::branch("develop")])]);
	assert!(
		row_list.contains(&"INFO develop".to_owned()),
		"{row_list:?}"
	);
}

#[test]
fn cancelled_pick_records_cancelled() {
	let (picked, info_list, _) = picked_info(ScriptedAnswer::Pick(None));
	assert_eq!(picked.unwrap(), None);
	assert_eq!(info_list, [Event::Info(vec![word::cancelled()])]);
}

#[test]
fn interrupted_pick_records_cancelled() {
	let (picked, info_list, _) = picked_info(ScriptedAnswer::Interrupt);
	assert_eq!(format!("{picked:?}"), "Err(Interrupted)");
	assert_eq!(info_list, [Event::Info(vec![word::cancelled()])]);
}
