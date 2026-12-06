use std::io;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;

use super::followed::{
	COL_COUNT, PREFIX, ROW_COUNT, STEP, followed_on_terminal, task_opening, timed_output,
};
use crate::console::{Stdio, Terminal};
use crate::event::TerminalSize;
use crate::event_log::follow_task::follow_task;
use crate::test_support::captured::{captured, failing};
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::TTY;
use crate::test_support::run_input::START;
use crate::test_support::size_handle::SizeHandle;

#[tokio::test(start_paused = true)]
async fn follow_task_failing_to_leave_the_live_region_is_write_error() {
	let mut run = LiveRun::start(&task_opening());
	run.end();
	let clock = SystemClock::at(START);
	let mut follow = captured(None);
	let _end = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	)
	.await
	.unwrap();
	let text = follow.out.text().unwrap();
	assert!(text.ends_with("\x1b[?7h\r\x1b[J"), "{text:?}");
	let mut stdio = failing(Some(text.len().saturating_sub(4)), None);
	let error = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut stdio,
		TTY,
		&clock,
		&|| false,
	)
	.await
	.unwrap_err();
	assert!(
		error.to_string().starts_with("cannot write output: "),
		"{error}"
	);
}

#[tokio::test(start_paused = true)]
async fn follow_task_failing_to_redraw_at_the_new_size_is_write_error() {
	let mut record_list = task_opening();
	record_list.push(timed_output(100, "a"));
	let run = LiveRun::start(&record_list);
	let (_end, text) = followed_on_terminal(run.path(), &|| true).await;
	let erase = "\x1b[1F\x1b[J";
	assert!(text.ends_with(erase), "{text:?}");
	let size = SizeHandle::new(Some(TerminalSize {
		cols: COL_COUNT,
		rows: ROW_COUNT,
	}));
	let polled = size.clone();
	let mut stdio = Stdio::new(
		Box::new(FailingWriter::after_byte(
			text.len().saturating_sub(erase.len()),
		)),
		Box::new(io::sink()),
		Terminal {
			is_terminal: true,
			size: size.get(),
			stderr_is_terminal: true,
		},
	)
	.with_size_poll(move || polled.get());
	let clock = SystemClock::at(START);
	let resize = async {
		clock.sleep(STEP).await;
		size.set(Some(TerminalSize {
			cols: COL_COUNT,
			rows: 3,
		}));
	};
	let following = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut stdio,
		TTY,
		&clock,
		&|| false,
	);
	let (end, ()) = tokio::join!(following, resize);
	assert!(
		end.unwrap_err()
			.to_string()
			.starts_with("cannot write output: "),
	);
}
