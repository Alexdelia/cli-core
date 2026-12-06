use std::time::Duration;

use clock::{Clock as _, SystemClock};

use super::follow_ready::{follow_quietly_until_ready, follow_until_ready};
use crate::console::Mode;
use crate::event::{ChildExit, Event, FollowEnd, ReadyEnd, Record, TaskOutcome};
use crate::label;
use crate::resource;
use crate::test_support::captured::captured;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::{PLAIN, TTY};
use crate::test_support::run_input::START;
use crate::test_support::script;

const STEP: Duration = Duration::from_secs(1);
const SLICE: Duration = Duration::from_millis(100);
const ROW_COUNT: u16 = 6;
const COL_COUNT: u16 = 60;
const BACKLOG_TASK_COUNT: u32 = 6000;

fn opening() -> Vec<Record> {
	vec![
		script::run_started(None),
		script::started_with(0, "multi-simu", &["fake-listener"]),
		script::output(0, "listening"),
		script::tick(0),
	]
}

fn ready() -> Record {
	script::at(
		None,
		Event::Info(vec![resource::ready(
			label!("multi-simu"),
			&[(label!("simulator"), 30002)],
		)]),
	)
}

fn ready_within() -> Duration {
	STEP.saturating_add(SLICE.saturating_mul(2))
}

async fn followed_in(run: &LiveRun, clock: &SystemClock, mode: Mode) -> (ReadyEnd, String) {
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let end = follow_until_ready(run.path(), &mut follow.stdio, mode, false, clock)
		.await
		.unwrap();
	(end, follow.out.text().unwrap())
}

async fn followed(run: &LiveRun, clock: &SystemClock) -> (ReadyEnd, String) {
	followed_in(run, clock, PLAIN).await
}

#[tokio::test(start_paused = true)]
async fn follow_stops_at_the_ready_record_while_the_run_goes_on() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&[ready()]);
	};
	let ((end, out), ()) = tokio::join!(followed(&run, &clock), write);
	assert_eq!(end, ReadyEnd::Ready);
	assert!(clock.elapsed() <= ready_within());
	assert_eq!(out, "info: ready multi-simu simulator:30002\n");
}

#[tokio::test(start_paused = true)]
async fn live_follow_draws_the_running_task_before_the_ready_line() {
	let run = LiveRun::start(&opening());
	run.append_record_list(&[ready()]);
	let clock = SystemClock::at(START);
	let (end, out) = followed_in(&run, &clock, TTY).await;
	assert_eq!(end, ReadyEnd::Ready);
	let running = out.find("multi-simu").unwrap();
	let ready = out.find("ready").unwrap();
	assert!(running < ready, "{out:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_of_a_run_ending_unready_gives_its_worst_task_end() {
	let mut run = LiveRun::start(&opening());
	run.append_record_list(&[
		script::exited(0, TaskOutcome::Failed, 5, ChildExit::Code(3)),
		script::summary(TaskOutcome::Failed, 0, 1, 5),
	]);
	run.end();
	let clock = SystemClock::at(START);
	let (end, out) = followed(&run, &clock).await;
	assert_eq!(
		end,
		ReadyEnd::Ended(FollowEnd::Failed {
			code: 3_i32,
			task: label!("multi-simu"),
		})
	);
	assert!(out.contains("KO multi-simu"), "{out}");
}

#[tokio::test(start_paused = true)]
async fn follow_of_a_missing_run_is_a_render_error() {
	let dir = tempfile::tempdir().unwrap();
	let clock = SystemClock::at(START);
	let mut follow = captured(None);
	let error = follow_until_ready(dir.path(), &mut follow.stdio, PLAIN, false, &clock)
		.await
		.unwrap_err();
	assert!(
		error.to_string().starts_with("cannot read the event log "),
		"{error}"
	);
}

#[tokio::test(start_paused = true)]
async fn quiet_follow_returns_at_the_ready_record() {
	let run = LiveRun::start(&opening());
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&[ready()]);
	};
	let (end, ()) = tokio::join!(follow_quietly_until_ready(run.path(), &clock), write);
	assert_eq!(end.unwrap(), ReadyEnd::Ready);
	assert!(clock.elapsed() <= ready_within());
}

fn backlog_after_ready() -> Vec<Record> {
	let mut record_list = opening();
	record_list.push(ready());
	for id in 1..=BACKLOG_TASK_COUNT {
		record_list.push(script::started(id, "build"));
		record_list.push(script::finished(id, TaskOutcome::Passed, 1));
	}
	record_list
}

#[tokio::test(start_paused = true)]
async fn follow_stops_at_ready_within_one_chunk_of_a_long_backlog() {
	let run = LiveRun::start(&backlog_after_ready());
	let clock = SystemClock::at(START);
	let (end, out) = followed(&run, &clock).await;
	assert_eq!(end, ReadyEnd::Ready);
	assert!(
		out.contains("info: ready multi-simu simulator:30002\n"),
		"{out}"
	);
	let shown_count = out.lines().count();
	let half = usize::try_from(BACKLOG_TASK_COUNT.checked_div(2).unwrap()).unwrap();
	assert!(shown_count < half, "{shown_count}");
}

#[tokio::test(start_paused = true)]
async fn quiet_follow_of_a_ready_backlog_gives_ready() {
	let run = LiveRun::start(&backlog_after_ready());
	let clock = SystemClock::at(START);
	let end = follow_quietly_until_ready(run.path(), &clock)
		.await
		.unwrap();
	assert_eq!(end, ReadyEnd::Ready);
}

#[tokio::test(start_paused = true)]
async fn quiet_follow_of_an_ended_run_gives_its_end() {
	let mut run = LiveRun::start(&opening());
	run.end();
	let clock = SystemClock::at(START);
	let end = follow_quietly_until_ready(run.path(), &clock)
		.await
		.unwrap();
	assert_eq!(end, ReadyEnd::Ended(FollowEnd::Gone));
}
