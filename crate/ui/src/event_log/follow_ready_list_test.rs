use std::path::PathBuf;
use std::slice;
use std::time::Duration;

use clock::{Clock as _, SystemClock};

use super::follow_ready_list::follow_list_until_ready;
use super::render_error::RenderError;
use crate::console::{Mode, Stdio, Terminal};
use crate::event::{ChildExit, Event, FollowEnd, ReadyEnd, Record, TaskOutcome, TerminalSize};
use crate::label;
use crate::resource::{self, Label};
use crate::test_support::captured::captured;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::run_input::START;
use crate::test_support::script;

const SLICE: Duration = Duration::from_millis(100);
const ROW_COUNT: u16 = 8;
const COL_COUNT: u16 = 80;
const NAME_LIST: [&str; 5] = ["db", "multi-simu", "api", "fuzzy-api", "fileguard"];
const READY_SECOND_LIST: [u64; 5] = [5, 1, 4, 2, 3];

fn opening(name: &str) -> Vec<Record> {
	vec![
		script::run_started(None),
		script::started_with(0, name, &["fake-listener"]),
		script::output(0, &format!("{name} listening")),
	]
}

fn ready(name: &str) -> Record {
	script::at(
		None,
		Event::Info(vec![resource::ready(
			Label::parse(name).unwrap(),
			&[(label!("port"), 30000)],
		)]),
	)
}

fn path_list(run_list: &[LiveRun]) -> Vec<PathBuf> {
	run_list
		.iter()
		.map(|run| run.path().to_path_buf())
		.collect()
}

async fn followed(
	dir_list: &[PathBuf],
	clock: &SystemClock,
	mode: Mode,
) -> (Vec<Result<ReadyEnd, RenderError>>, String) {
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let end_list = follow_list_until_ready(dir_list, &mut follow.stdio, mode, false, clock).await;
	(end_list, follow.out.text().unwrap())
}

fn all_ready(end_list: &[Result<ReadyEnd, RenderError>]) -> bool {
	end_list
		.iter()
		.all(|end| matches!(end.as_ref(), Ok(&ReadyEnd::Ready)))
}

fn slowest() -> Duration {
	Duration::from_secs(5)
}

async fn five_ready_at_a_different_time(mode: Mode) -> (Duration, String) {
	let run_list: Vec<LiveRun> = NAME_LIST
		.iter()
		.map(|name| LiveRun::start(&opening(name)))
		.collect();
	let clock = SystemClock::at(START);
	let mut order: Vec<usize> = (0..NAME_LIST.len()).collect();
	order.sort_by_key(|index| READY_SECOND_LIST[*index]);
	let write = async {
		let mut at = 0;
		for index in &order {
			let second = READY_SECOND_LIST[*index];
			clock
				.sleep(Duration::from_secs(second.saturating_sub(at)))
				.await;
			at = second;
			run_list[*index].append_record_list(&[ready(NAME_LIST[*index])]);
		}
	};
	let dir_list = path_list(&run_list);
	let ((end_list, out), ()) = tokio::join!(followed(&dir_list, &clock, mode), write);
	assert!(all_ready(&end_list), "{end_list:?}");
	(clock.elapsed(), out)
}

#[tokio::test(start_paused = true)]
async fn list_follow_lasts_as_long_as_the_slowest_run() {
	let (elapsed, out) = five_ready_at_a_different_time(PLAIN).await;
	assert!(elapsed >= slowest(), "{elapsed:?}");
	assert!(
		elapsed <= slowest().saturating_add(SLICE.saturating_mul(2)),
		"{elapsed:?}"
	);
	for name in NAME_LIST {
		assert!(
			out.contains(&format!("info: ready {name} port:30000\n")),
			"{out}"
		);
	}
}

#[tokio::test(start_paused = true)]
async fn live_list_follow_draws_one_run_at_a_time_and_every_ready_line() {
	let (elapsed, out) = five_ready_at_a_different_time(TTY).await;
	assert!(
		elapsed <= slowest().saturating_add(SLICE.saturating_mul(2)),
		"{elapsed:?}"
	);
	assert_eq!(out.matches("ready").count(), NAME_LIST.len(), "{out:?}");
	for name in NAME_LIST {
		assert!(out.contains(name), "{out:?}");
	}
	assert!(out.contains("\r\x1b[J"), "{out:?}");
}

#[tokio::test(start_paused = true)]
async fn each_run_gets_its_own_end() {
	let ready_run = LiveRun::start(&opening("api"));
	ready_run.append_record_list(&[ready("api")]);
	let mut failed_run = LiveRun::start(&opening("db"));
	failed_run.append_record_list(&[
		script::exited(0, TaskOutcome::Failed, 5, ChildExit::Code(3)),
		script::summary(TaskOutcome::Failed, 0, 1, 5),
	]);
	failed_run.end();
	let corrupt_run = LiveRun::start(&opening("fileguard"));
	corrupt_run.append("{\n");
	let missing = tempfile::tempdir().unwrap();
	let dir_list = vec![
		missing.path().to_path_buf(),
		failed_run.path().to_path_buf(),
		corrupt_run.path().to_path_buf(),
		ready_run.path().to_path_buf(),
	];
	let clock = SystemClock::at(START);
	let (end_list, out) = followed(&dir_list, &clock, PLAIN).await;
	let _missing = end_list[0].as_ref().unwrap_err();
	assert_eq!(
		end_list[1].as_ref().unwrap(),
		&ReadyEnd::Ended(FollowEnd::Failed {
			code: 3_i32,
			task: label!("db"),
		})
	);
	let _corrupt = end_list[2].as_ref().unwrap_err();
	assert_eq!(end_list[3].as_ref().unwrap(), &ReadyEnd::Ready);
	assert!(out.contains("KO db"), "{out}");
	assert!(out.contains("info: ready api"), "{out}");
}

#[tokio::test(start_paused = true)]
async fn failed_task_before_ready_keeps_the_follow_going() {
	let run = LiveRun::start(&opening("db"));
	run.append_record_list(&[
		script::started_with(1, "db-migrate", &["sqlx", "migrate", "run"]),
		script::exited(1, TaskOutcome::Failed, 5, ChildExit::Code(1)),
		script::warn("seed from feature unusable (exit 1), db falls back to empty"),
	]);
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(Duration::from_secs(1)).await;
		run.append_record_list(&[ready("db")]);
	};
	let dir_list = path_list(slice::from_ref(&run));
	let ((end_list, out), ()) = tokio::join!(followed(&dir_list, &clock, PLAIN), write);
	assert_eq!(end_list[0].as_ref().unwrap(), &ReadyEnd::Ready);
	let failed = out.find("KO db-migrate").unwrap();
	let ready = out.find("info: ready db").unwrap();
	assert!(failed < ready, "{out}");
}

#[tokio::test(start_paused = true)]
async fn failed_focus_hands_the_live_region_on() {
	let corrupt_run = LiveRun::start(&opening("db"));
	corrupt_run.append("{\n");
	let ready_run = LiveRun::start(&opening("api"));
	ready_run.append_record_list(&[ready("api")]);
	let clock = SystemClock::at(START);
	let (end_list, out) = followed(&path_list(&[corrupt_run, ready_run]), &clock, TTY).await;
	let _corrupt = end_list[0].as_ref().unwrap_err();
	assert_eq!(end_list[1].as_ref().unwrap(), &ReadyEnd::Ready);
	assert!(out.contains("ready"), "{out:?}");
}

#[tokio::test(start_paused = true)]
async fn unwritable_console_fails_every_run() {
	let run_list: Vec<LiveRun> = ["db", "api"]
		.iter()
		.map(|name| LiveRun::start(&opening(name)))
		.collect();
	let clock = SystemClock::at(START);
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(FailingWriter::after(0)),
		Terminal {
			is_terminal: true,
			size: Some(TerminalSize {
				cols: COL_COUNT,
				rows: ROW_COUNT,
			}),
			stderr_is_terminal: true,
		},
	);
	let end_list =
		follow_list_until_ready(&path_list(&run_list), &mut stdio, TTY, false, &clock).await;
	assert!(end_list.iter().all(Result::is_err), "{end_list:?}");
}

#[tokio::test(start_paused = true)]
async fn empty_list_follows_nothing() {
	let clock = SystemClock::at(START);
	let (end_list, out) = followed(&[], &clock, PLAIN).await;
	assert!(end_list.is_empty());
	assert_eq!(out, "");
	assert_eq!(clock.elapsed(), Duration::ZERO);
}
