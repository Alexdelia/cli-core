use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;

use super::followed::{PREFIX, SLICE, STEP, followed};
use crate::event::{FollowEnd, SCHEMA, encode};
use crate::event_log::follow_task::follow_task;
use crate::test_support::captured::failing;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::PLAIN;
use crate::test_support::run_input::START;
use crate::test_support::script;

fn newer_schema_run() -> LiveRun {
	let header = encode(&script::run_started(None)).replace(
		&format!("\"schema\":{SCHEMA}"),
		&format!("\"schema\":{}", SCHEMA.saturating_add(1)),
	);
	let run = LiveRun::start(&[]);
	run.append(&format!("{header}\n"));
	run
}

fn waiting_line(dir: &Path) -> String {
	format!(
		"warning: run {} has schema 4, this version reads schema 3, waiting for it to end\n",
		dir.display()
	)
}

#[tokio::test(start_paused = true)]
async fn newer_schema_in_flight_waits_on_the_lock() {
	let mut run = newer_schema_run();
	let dir = run.path().to_path_buf();
	let clock = SystemClock::at(START);
	let write = async {
		clock.sleep(STEP).await;
		run.end();
	};
	let ((end, out, err), ()) = tokio::join!(
		followed(&dir, Timestamp::UNIX_EPOCH, &clock, &|| false),
		write
	);
	assert_eq!(end.unwrap(), FollowEnd::Unread);
	assert_eq!((out, err), (String::new(), waiting_line(&dir)));
	let elapsed = clock.elapsed();
	assert!(elapsed >= STEP, "{elapsed:?}");
	assert!(elapsed <= STEP.saturating_add(SLICE), "{elapsed:?}");
}

#[tokio::test(start_paused = true)]
async fn newer_schema_in_flight_stops_when_released() {
	let run = newer_schema_run();
	let clock = SystemClock::at(START);
	let released = AtomicBool::new(false);
	let release = async {
		clock.sleep(STEP).await;
		released.store(true, Ordering::Relaxed);
	};
	let is_released = || released.load(Ordering::Relaxed);
	let ((end, _out, err), ()) = tokio::join!(
		followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &is_released),
		release
	);
	assert_eq!(end.unwrap(), FollowEnd::Unread);
	assert_eq!(err, waiting_line(run.path()));
	let elapsed = clock.elapsed();
	assert!(elapsed >= STEP, "{elapsed:?}");
	assert!(elapsed <= STEP.saturating_add(SLICE), "{elapsed:?}");
}

#[tokio::test(start_paused = true)]
async fn newer_schema_warning_that_cannot_be_written_is_write_error() {
	let run = newer_schema_run();
	let clock = SystemClock::at(START);
	let mut stdio = failing(None, Some(0));
	let end = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut stdio,
		PLAIN,
		&clock,
		&|| false,
	)
	.await;
	assert!(end.unwrap_err().is_broken_pipe());
	assert_eq!(clock.elapsed(), Duration::ZERO);
}

#[tokio::test(start_paused = true)]
async fn older_unknown_schema_is_still_an_error() {
	let header =
		encode(&script::run_started(None)).replace(&format!("\"schema\":{SCHEMA}"), "\"schema\":0");
	let run = LiveRun::start(&[]);
	run.append(&format!("{header}\n"));
	let clock = SystemClock::at(START);
	let (end, _out, _err) = followed(run.path(), Timestamp::UNIX_EPOCH, &clock, &|| false).await;
	assert!(
		end.unwrap_err()
			.to_string()
			.ends_with("has schema 0, this version reads schema 3"),
	);
	assert_eq!(clock.elapsed(), Duration::ZERO);
}
