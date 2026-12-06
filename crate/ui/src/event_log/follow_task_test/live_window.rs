use clock::{Clock as _, SystemClock};
use jiff::Timestamp;

use super::followed::{
	COL_COUNT, PREFIX, ROW_COUNT, START_LINE, STEP, finished_line, running_line, screen, shown,
	task_opening, timed_end, timed_output,
};
use crate::event::{ChildExit, FollowEnd, Record, TaskOutcome, TerminalSize};
use crate::event_log::follow_task::follow_task;
use crate::glyph::GlyphMode;
use crate::label;
use crate::test_support::captured::captured;
use crate::test_support::live_run::LiveRun;
use crate::test_support::preset_mode::TTY;
use crate::test_support::run_input::START;
use crate::test_support::screen::{history, history_cell_fgcolor, visible};
use crate::test_support::script;
use crate::test_support::tty_terminal::terminal_in;

#[tokio::test(start_paused = true)]
async fn follow_task_draws_the_live_window() {
	let run = LiveRun::start(&task_opening());
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let out = follow.out.clone();
	let write = async {
		clock.sleep(STEP).await;
		run.append_record_list(&[
			timed_output(100, "a"),
			timed_output(200, "b"),
			timed_output(300, "c"),
		]);
		clock.sleep(STEP).await;
		let running = shown(&out.text().unwrap());
		run.append_record_list(&timed_end());
		running
	};
	let following = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	);
	let (end, running) = tokio::join!(following, write);
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert_eq!(running, [&running_line("0s"), "a", "b", "c"]);
	assert_eq!(shown(&out.text().unwrap()), [finished_line("340ms")]);
}

#[tokio::test(start_paused = true)]
async fn follow_task_attached_late_draws_what_exists() {
	let mut record_list = task_opening();
	record_list.extend([timed_output(100, "a"), timed_output(200, "b")]);
	let run = LiveRun::start(&record_list);
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let out = follow.out.clone();
	let write = async {
		let attached = shown(&out.text().unwrap());
		clock.sleep(STEP).await;
		run.append_record_list(&[timed_output(300, "c")]);
		clock.sleep(STEP).await;
		let grown = shown(&out.text().unwrap());
		run.append_record_list(&timed_end());
		(attached, grown)
	};
	let following = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	);
	let (end, (attached, grown)) = tokio::join!(following, write);
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert_eq!(attached, [&running_line("0s"), "a", "b"]);
	assert_eq!(grown, [&running_line("0s"), "a", "b", "c"]);
}

fn leader_record_list() -> Vec<Record> {
	let mut record_list = vec![
		script::run_started(Some((ROW_COUNT, COL_COUNT))),
		script::started(1, "build-api-cargo"),
	];
	record_list.extend(script::output_list(10, 30, 1, 9));
	record_list.push(script::timed(300, script::tick(1)));
	record_list.push(script::timed(
		400,
		script::exited(1, TaskOutcome::Failed, 400, ChildExit::Code(101)),
	));
	record_list
}

#[tokio::test(start_paused = true)]
async fn follow_task_screen_equals_leader_screen() {
	let record_list = leader_record_list();
	let mut run = LiveRun::start(&record_list);
	run.end();
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let end = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	)
	.await;
	assert_eq!(
		end.unwrap(),
		FollowEnd::Failed {
			code: 101_i32,
			task: label!("build-api-cargo"),
		}
	);
	let mut leader = terminal_in(
		run.path(),
		GlyphMode::Ascii,
		(ROW_COUNT, COL_COUNT),
		&record_list,
	);
	let mut follower = screen(&follow.out.text().unwrap());
	assert_eq!(visible(&follower), visible(&leader));
	let row_list = history(&mut follower);
	assert_eq!(row_list, history(&mut leader));
	let pointer = run.path().join("build-api-cargo.log").display().to_string();
	let pointer_row_count = pointer.chars().count().div_ceil(usize::from(COL_COUNT));
	assert_eq!(
		row_list.len(),
		pointer_row_count.saturating_add(11),
		"{row_list:?}"
	);
	assert!(row_list.concat().contains(&pointer), "{row_list:?}");
}

#[tokio::test(start_paused = true)]
async fn follow_task_shows_child_color() {
	let mut record_list = task_opening();
	record_list.push(script::timed(
		100,
		script::output_byte_record(1, b"\x1b[31mred\x1b[0m"),
	));
	let run = LiveRun::start(&record_list);
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let out = follow.out.clone();
	let write = async {
		clock.sleep(STEP).await;
		let running = screen(&out.text().unwrap());
		run.append_record_list(&timed_end());
		running
	};
	let following = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	);
	let (end, running) = tokio::join!(following, write);
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert_eq!(visible(&running), [&running_line("0s"), "red"]);
	let cell = running.screen().cell(1, 0).unwrap();
	assert_eq!(cell.fgcolor(), vt100::Color::Idx(1));
}

#[tokio::test(start_paused = true)]
async fn follow_task_failure_block_keeps_child_color() {
	let mut record_list = task_opening();
	record_list.push(script::timed(100, script::output(1, "\x1b[31mboom")));
	record_list.push(script::timed(
		900,
		script::exited(1, TaskOutcome::Failed, 900, ChildExit::Code(101)),
	));
	let mut run = LiveRun::start(&record_list);
	run.end();
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let end = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	)
	.await;
	assert_eq!(
		end.unwrap(),
		FollowEnd::Failed {
			code: 101_i32,
			task: label!("build-api-cargo"),
		}
	);
	let mut follower = screen(&follow.out.text().unwrap());
	assert_eq!(history(&mut follower)[..2], [START_LINE, "boom"]);
	assert_eq!(
		history_cell_fgcolor(&mut follower, 1, 0),
		Some(vt100::Color::Idx(1))
	);
}

#[tokio::test(start_paused = true)]
async fn follow_task_redraws_at_the_new_size() {
	let mut record_list = task_opening();
	record_list.extend(
		(1_i64..=5).map(|index| timed_output(index.saturating_mul(100), &format!("l{index}"))),
	);
	let run = LiveRun::start(&record_list);
	let clock = SystemClock::at(START);
	let mut follow = captured(Some((ROW_COUNT, COL_COUNT)));
	let out = follow.out.clone();
	let size = follow.size.clone();
	let write = async {
		clock.sleep(STEP).await;
		let before = out.text().unwrap().len();
		size.set(Some(TerminalSize {
			cols: COL_COUNT,
			rows: 3,
		}));
		clock.sleep(STEP).await;
		let resized = out.text().unwrap().get(before..).unwrap().to_owned();
		run.append_record_list(&timed_end());
		resized
	};
	let following = follow_task(
		run.path(),
		PREFIX,
		Timestamp::UNIX_EPOCH,
		&mut follow.stdio,
		TTY,
		&clock,
		&|| false,
	);
	let (end, resized) = tokio::join!(following, write);
	assert_eq!(end.unwrap(), FollowEnd::Passed);
	assert!(
		resized.contains("l4") && resized.contains("l5"),
		"{resized:?}"
	);
	assert!(!resized.contains("l3"), "{resized:?}");
}
