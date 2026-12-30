use std::path::{Path, PathBuf};
use std::pin::pin;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use tokio_util::sync::CancellationToken;
use ui::run_dir::DEFAULT_RETENTION;
use ui::test_support::captured::captured;
use ui::test_support::preset_mode::TTY;
use ui::test_support::private_root::private_root;
use ui::test_support::recorded::{event_list, recorded};
use ui::test_support::run_input::{at, task_start};
use ui::test_support::scripted_prompter::{ScriptedAnswer, ScriptedPrompter};
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{
	AskError, Event, EventLog, Mode, Stdio, TaskId, TaskOutcome, TerminalSize, label, resource,
};

use super::queue_budget::QueueBudget;
use super::{Journal, QUEUE_BYTE_LIMIT, log_thread};
use crate::error::ProcError;
use crate::test_support::block_on::block_on;
use crate::test_support::closed::closed;
use crate::test_support::poll_once::poll_once;
use crate::test_support::run_input::{PLAIN, header, stdio};

const CHILD_BYTE_LIST: &[u8] = b"child bytes\r\n";

fn served<T>(
	stdio: &mut Stdio,
	root: &Path,
	mode: Mode,
	cancel: &CancellationToken,
	act: impl FnOnce(&Journal) -> T,
) -> (T, PathBuf) {
	let log = EventLog::open(stdio, root, header(), mode, at(0), DEFAULT_RETENTION).unwrap();
	let run_dir = log.run_dir().to_path_buf();
	let result = thread::scope(|scope| {
		let (journal, log_thread) = log_thread(scope, log, cancel.clone(), QUEUE_BYTE_LIMIT);
		let result = act(&journal);
		let _: TaskOutcome =
			closed(log_thread.close(at(9), Duration::from_millis(9), false, false)).unwrap();
		result
	});
	(result, run_dir)
}

#[test]
fn pick_answers_with_the_prompted_index() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let live = captured(Some((10, 80)));
	let mut stdio = live
		.stdio
		.with_prompter(Box::new(ScriptedPrompter::new(vec![ScriptedAnswer::Pick(
			Some(1),
		)])));
	let item_list = vec![
		resource::label(label!("demo-1")),
		resource::label(label!("main")),
	];
	let (answer, run_dir) = served(
		&mut stdio,
		&root,
		TTY,
		&CancellationToken::new(),
		|journal| block_on(journal.pick(at(1), item_list)),
	);
	assert_eq!(answer.unwrap(), Some(1));
	assert!(
		event_list(&run_dir)
			.unwrap()
			.contains(&Event::Info(vec![resource::label(label!("main"))]))
	);
}

#[test]
fn draw_between_hold_and_release_reaches_the_console() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let out = SharedBuffer::default();
	let mut stdio = stdio(Box::new(out.clone()));
	let ((), _run_dir) = served(
		&mut stdio,
		&root,
		PLAIN,
		&CancellationToken::new(),
		|journal| {
			journal.hold_live(at(1));
			let permit = poll_once(pin!(journal.reserve_raw(CHILD_BYTE_LIST))).unwrap();
			journal.draw(CHILD_BYTE_LIST.to_vec(), permit);
			journal.release_live(at(2));
			block_on(journal.flushed());
		},
	);
	assert!(out.byte_string().starts_with(CHILD_BYTE_LIST));
}

#[test]
fn run_tick_records_a_tick_without_a_task() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = stdio(Box::new(SharedBuffer::default()));
	let ((), run_dir) = served(
		&mut stdio,
		&root,
		PLAIN,
		&CancellationToken::new(),
		|journal| {
			let permit = poll_once(pin!(journal.reserve(1))).unwrap();
			journal.run_tick(at(1), permit);
		},
	);
	let tick_list: Vec<_> = recorded(&run_dir)
		.unwrap()
		.into_iter()
		.filter(|record| record.event == Event::Tick)
		.map(|record| record.task)
		.collect();
	assert_eq!(tick_list, [None]);
}

#[test]
fn check_size_records_the_new_terminal_size() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut live = captured(Some((24, 80)));
	let size = TerminalSize {
		cols: 100,
		rows: 30,
	};
	let window = live.size.clone();
	let ((), run_dir) = served(
		&mut live.stdio,
		&root,
		TTY,
		&CancellationToken::new(),
		|journal| {
			window.set(Some(size));
			journal.check_size(at(1));
		},
	);
	assert!(
		event_list(&run_dir)
			.unwrap()
			.contains(&Event::Resized(size))
	);
}

fn confirm_stdio(answer: ScriptedAnswer) -> Stdio {
	captured(Some((10, 80)))
		.stdio
		.with_prompter(Box::new(ScriptedPrompter::new(vec![answer])))
}

#[test]
fn confirm_answers_with_the_prompted_choice() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = confirm_stdio(ScriptedAnswer::Confirm(true));
	let question = vec![resource::label(label!("clean"))];
	let (answer, _run_dir) = served(
		&mut stdio,
		&root,
		TTY,
		&CancellationToken::new(),
		|journal| block_on(journal.confirm(at(1), question)),
	);
	assert!(answer.unwrap());
}

#[test]
fn cancelling_the_session_interrupts_a_waiting_prompt() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let mut stdio = confirm_stdio(ScriptedAnswer::WaitUntilInterrupted);
	let question = vec![resource::label(label!("clean"))];
	let cancel = CancellationToken::new();
	let (answer, _run_dir) = served(&mut stdio, &root, TTY, &cancel, |journal| {
		let mut asking = pin!(journal.confirm(at(1), question));
		assert!(poll_once(asking.as_mut()).is_none());
		cancel.cancel();
		block_on(asking)
	});
	assert!(matches!(answer, Err(AskError::Interrupted)), "{answer:?}");
}

#[test]
fn journal_without_its_log_thread_never_waits_for_it() {
	let (sender, _) = mpsc::channel();
	let broken = CancellationToken::new();
	broken.cancel();
	let budget = QueueBudget::new(QUEUE_BYTE_LIMIT);
	let journal = Journal::new(sender, broken, budget, PathBuf::from("/run"));
	assert_eq!(
		journal.start(at(1), task_start(label!("late"))),
		Err(ProcError::LogBroken)
	);
	let answer = block_on(journal.confirm(at(1), vec![resource::label(label!("clean"))]));
	assert!(matches!(answer, Err(AskError::Io(_))), "{answer:?}");
	block_on(journal.flushed());
	assert_eq!(block_on(journal.log_path(TaskId(0))), None);
	drop(block_on(journal.hand_over(at(2))));
}
