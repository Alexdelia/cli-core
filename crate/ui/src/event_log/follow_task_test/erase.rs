use std::iter;
use std::pin::pin;
use std::task::{self, Waker};

use clock::SystemClock;
use jiff::Timestamp;

use super::followed::{
	COL_COUNT, PREFIX, ROW_COUNT, followed, followed_on_terminal, shown, task_opening, timed_end,
	timed_output,
};
use crate::event::FollowEnd;
use crate::event_log::follow_task::follow_task;
use crate::test_support::captured::captured;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::TTY;
use crate::test_support::run_input::START;

#[tokio::test(start_paused = true)]
async fn follow_task_erases_the_live_region_when_the_leader_is_gone() {
	let mut record_list = task_opening();
	record_list.push(timed_output(100, "a"));
	let mut run = LiveRun::start(&record_list);
	run.end();
	let (end, text) = followed_on_terminal(run.path(), &|| false).await;
	assert_eq!(end, FollowEnd::Gone);
	assert!(text.contains('a'), "{text:?}");
	assert!(shown(&text).is_empty(), "{text:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_erases_the_live_region_when_released_mid_task() {
	let mut record_list = task_opening();
	record_list.push(timed_output(100, "a"));
	let run = LiveRun::start(&record_list);
	let (end, text) = followed_on_terminal(run.path(), &|| true).await;
	assert_eq!(end, FollowEnd::Gone);
	assert!(text.contains('a'), "{text:?}");
	assert!(shown(&text).is_empty(), "{text:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_reads_what_the_leader_wrote_before_releasing() {
	let run = LiveRun::start(&task_opening());
	let clock = SystemClock::at(START);
	let release = || {
		run.append_record_list(&timed_end()[..1]);
		true
	};
	let (end, out, _err) = followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &release).await;
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert!(out.contains("OK build-api-cargo 340ms"), "{out}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_released_reads_an_exit_after_a_backlog_over_one_chunk() {
	let mut record_list = task_opening();
	let filler = "x".repeat(400);
	record_list.extend(iter::repeat_with(|| timed_output(100, &filler)).take(1000));
	record_list.extend(timed_end());
	let run = LiveRun::start(&record_list);
	let clock = SystemClock::at(START);
	let (end, out, _err) = followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &|| true).await;
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert!(out.contains("OK build-api-cargo 340ms"), "{out}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_dropped_erases_the_live_region() {
	let mut record_list = task_opening();
	record_list.push(timed_output(100, "a"));
	let run = LiveRun::start(&record_list);
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	{
		let mut following = pin!(follow_task(
			run.path(),
			PREFIX,
			Timestamp::UNIX_EPOCH,
			&mut follow.stdio,
			TTY,
			&clock,
			&|| false,
		));
		let polled = following
			.as_mut()
			.poll(&mut task::Context::from_waker(Waker::noop()));
		assert!(polled.is_pending());
	}
	let text = follow.out.text().unwrap();
	assert!(text.contains('a'), "{text:?}");
	assert!(shown(&text).is_empty(), "{text:?}");
}
