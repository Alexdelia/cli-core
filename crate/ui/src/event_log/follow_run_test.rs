use std::path::Path;
use std::pin::pin;
use std::task::{self, Waker};
use std::time::Duration;

use clock::{Clock as _, SystemClock};

use super::follow_run::{follow_replay, follow_report};
use crate::event::{Record, Stream, TaskId, TaskOutcome};
use crate::event_log::{EventLog, render_report, render_run};
use crate::label;
use crate::run_dir::DEFAULT_RETENTION;
use crate::test_support::captured::captured;
use crate::test_support::emit_input::{header, line, task_end};
use crate::test_support::event_text::event_text;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::private_root::private_root;
use crate::test_support::run_input::{START, task_start};
use crate::test_support::script;

const STEP: Duration = Duration::from_secs(1);
const SLICE: Duration = Duration::from_millis(100);
const BACKLOG_TASK_COUNT: u32 = 2000;

fn opening() -> Vec<Record> {
	vec![
		script::run_started(None),
		script::started(0, "build"),
		script::output(0, "compiling"),
		script::finished(0, TaskOutcome::Passed, 340),
		script::started(1, "test"),
	]
}

fn closing() -> Vec<Record> {
	vec![
		script::output(1, "running"),
		script::finished(1, TaskOutcome::Passed, 20),
		script::warn("careful"),
		script::summary(TaskOutcome::Passed, 2, 2, 360),
	]
}

fn finished_report(dir: &Path) -> (String, String) {
	let mut report = captured(None);
	render_report(dir, &mut report.stdio, PLAIN, false, &|| false).unwrap();
	(report.out.text().unwrap(), report.err.text().unwrap())
}

async fn followed(dir: &Path, clock: &SystemClock) -> (String, String) {
	let mut follow = captured(None);
	follow_report(dir, &mut follow.stdio, PLAIN, false, clock)
		.await
		.unwrap();
	(follow.out.text().unwrap(), follow.err.text().unwrap())
}

fn backlog_line_count() -> usize {
	usize::try_from(BACKLOG_TASK_COUNT).unwrap()
}

#[tokio::test(start_paused = true)]
async fn follow_replay_shows_what_replay_shows_info_included() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&[script::info()]);
		run.append_record_list(&closing());
	};
	let mut follow = captured(None);
	let follow_done = follow_replay(run.path(), &mut follow.stdio, PLAIN, false, &clock);
	let (followed, ()) = tokio::join!(follow_done, write);
	followed.unwrap();
	let mut replay = captured(None);
	render_run(run.path(), &mut replay.stdio, PLAIN, false, &|| false).unwrap();
	let out = follow.out.text().unwrap();
	assert_eq!(out, replay.out.text().unwrap());
	assert_eq!(follow.err.text().unwrap(), replay.err.text().unwrap());
	assert!(out.contains("info: docker\n"), "{out}");
}

#[tokio::test(start_paused = true)]
async fn follow_renders_records_appended_until_the_summary() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&closing()[..2]);
		clock.sleep(STEP).await;
		run.append_record_list(&closing()[2..]);
	};
	let (shown, ()) = tokio::join!(followed(run.path(), &clock), write);
	let elapsed = clock.elapsed();
	assert!(elapsed >= STEP.saturating_mul(2), "{elapsed:?}");
	assert!(
		elapsed <= STEP.saturating_mul(2).saturating_add(SLICE),
		"{elapsed:?}"
	);
	let (out, err) = finished_report(run.path());
	assert_eq!(shown, (out.clone(), err));
	assert!(out.ends_with("OK test 20ms\nOK 2|0/2 360ms\n"), "{out}");
}

#[tokio::test(start_paused = true)]
async fn follow_completes_a_partial_last_line_before_decoding_it() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let rest = event_text(&closing());
	let (head, tail) = rest.split_at(rest.len().checked_div(3).unwrap());
	let write = async {
		clock.sleep(STEP).await;
		run.append(head);
		clock.sleep(STEP).await;
		run.append(tail);
	};
	let (shown, ()) = tokio::join!(followed(run.path(), &clock), write);
	assert_eq!(shown, finished_report(run.path()));
}

#[tokio::test(start_paused = true)]
async fn follow_ends_when_the_writer_is_gone_without_a_summary() {
	let mut run = LiveRun::start(&opening());
	let dir = run.path().to_path_buf();
	let clock = SystemClock::at(START);
	let finished = closing()[..2].to_vec();
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&finished);
		run.end();
	};
	let (shown, ()) = tokio::join!(followed(&dir, &clock), write);
	let elapsed = clock.elapsed();
	assert!(elapsed <= STEP.saturating_add(SLICE), "{elapsed:?}");
	let (out, err) = finished_report(run.path());
	assert!(out.ends_with("OK test 20ms\n"), "{out}");
	assert_eq!(shown, (out, err));
}

#[tokio::test(start_paused = true)]
async fn follow_of_a_finished_run_does_not_wait() {
	let mut run = LiveRun::start(&opening());
	run.end();
	let clock = SystemClock::at(START);
	let shown = followed(run.path(), &clock).await;
	assert_eq!(clock.elapsed(), Duration::ZERO);
	assert_eq!(shown, finished_report(run.path()));
}

#[tokio::test(start_paused = true)]
async fn follow_of_a_run_without_header_waits_for_it() {
	let run = LiveRun::start(&[]);
	let clock = SystemClock::at(START);
	let mut record_list = opening();
	record_list.extend(closing());
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&record_list);
	};
	let (shown, ()) = tokio::join!(followed(run.path(), &clock), write);
	assert_eq!(shown, finished_report(run.path()));
}

#[tokio::test(start_paused = true)]
async fn follow_of_a_dead_run_without_header_is_decode_error() {
	let mut run = LiveRun::start(&[]);
	let dir = run.path().to_path_buf();
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.end();
	};
	let mut follow = captured(None);
	let following = async {
		let followed = follow_report(&dir, &mut follow.stdio, PLAIN, false, &clock).await;
		(followed, clock.elapsed())
	};
	let ((followed, elapsed), ()) = tokio::join!(following, write);
	assert_eq!(
		followed.unwrap_err().to_string(),
		format!("invalid record at line 1 of {}/events.jsonl", dir.display())
	);
	assert!(elapsed >= STEP, "{elapsed:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_of_an_event_log_shows_its_live_output_once_it_finishes() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let clock = SystemClock::at(START);
	let mut live = captured(None);
	let mut log = EventLog::open(
		&mut live.stdio,
		&root,
		header(),
		PLAIN,
		clock.now(),
		DEFAULT_RETENTION,
	)
	.unwrap();
	let build = TaskId(0);
	log.task(clock.now(), build, task_start(label!("build")))
		.unwrap();
	log.output(clock.now(), build, Stream::Stdout, line("error[E0425]"))
		.unwrap();
	log.flush().unwrap();
	let dir = log.run_dir().to_path_buf();
	let write = async {
		clock.sleep(STEP).await;
		let failed = task_end(TaskOutcome::Failed, STEP);
		log.finish_task(clock.now(), build, failed).unwrap();
		log.flush().unwrap();
		clock.sleep(STEP).await;
		let _outcome = log.finish(clock.now(), clock.elapsed()).unwrap();
	};
	let (shown, ()) = tokio::join!(followed(&dir, &clock), write);
	assert_eq!(shown, finished_report(&dir));
	assert_eq!(shown, (live.out.text().unwrap(), live.err.text().unwrap()));
}

#[tokio::test(start_paused = true)]
async fn follow_of_a_run_without_an_event_file_is_read_error() {
	let tmp = tempfile::tempdir().unwrap();
	let clock = SystemClock::at(START);
	let mut follow = captured(None);
	let error = follow_report(tmp.path(), &mut follow.stdio, PLAIN, false, &clock)
		.await
		.unwrap_err();
	assert!(
		error.to_string().starts_with("cannot read the event log "),
		"{error}"
	);
}

#[tokio::test(start_paused = true)]
async fn follow_stops_at_a_corrupt_line() {
	let run = LiveRun::start(&opening());
	run.append("{\n");
	let clock = SystemClock::at(START);
	let mut follow = captured(None);
	let error = follow_report(run.path(), &mut follow.stdio, PLAIN, false, &clock)
		.await
		.unwrap_err();
	assert_eq!(
		error.to_string(),
		format!(
			"invalid record at line 6 of {}/events.jsonl",
			run.path().display()
		)
	);
	assert_eq!(clock.elapsed(), Duration::ZERO);
}

fn backlog() -> Vec<Record> {
	let mut record_list = vec![script::run_started(None)];
	for id in 0..BACKLOG_TASK_COUNT {
		record_list.push(script::started(id, "build"));
		record_list.push(script::finished(id, TaskOutcome::Passed, 1));
	}
	record_list
}

#[tokio::test(start_paused = true)]
async fn follow_of_an_ended_backlog_shows_all_of_it() {
	let mut run = LiveRun::start(&backlog());
	run.end();
	let clock = SystemClock::at(START);
	let shown = followed(run.path(), &clock).await;
	let (out, err) = finished_report(run.path());
	assert_eq!(out.lines().count(), backlog_line_count());
	assert_eq!(shown, (out, err));
}

#[tokio::test(start_paused = true)]
async fn follow_yields_between_bounded_drains_of_a_backlog() {
	let run = LiveRun::start(&backlog());
	let clock = SystemClock::at(START);
	let mut follow = captured(None);
	let mut followed = pin!(follow_report(
		run.path(),
		&mut follow.stdio,
		PLAIN,
		false,
		&clock
	));
	let polled = followed
		.as_mut()
		.poll(&mut task::Context::from_waker(Waker::noop()));
	assert!(polled.is_pending());
	let shown_count = follow.out.text().unwrap().lines().count();
	assert!(shown_count > 0, "{shown_count}");
	assert!(shown_count < backlog_line_count(), "{shown_count}");
}
