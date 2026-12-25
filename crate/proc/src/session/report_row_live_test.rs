#![cfg(feature = "report")]

use std::path::Path;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use ui::test_support::run_input::at;
use ui::test_support::shared_buffer::SharedBuffer;
use ui::{Event, Record, ReportOutcome, TaskId, label, prose, resource};

use crate::test_support::awaited_screen::AwaitedScreen;
use crate::test_support::paused_report::{paused_report_on, paused_report_tty};
use crate::test_support::paused_session::paused_report_session;
use crate::test_support::scripted_runner::ScriptedRunner;

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn tick_at_list(record_list: &[Record]) -> Vec<Timestamp> {
	record_list
		.iter()
		.filter(|record| record.event == Event::Tick)
		.map(|record| record.at)
		.collect()
}

#[test]
fn clock_ticks_from_the_start_of_a_row_to_its_end() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		let row = session.report_row(label!("typos")).unwrap();
		timer.sleep(millisecond(1500)).await;
		row.started();
		timer.sleep(millisecond(2500)).await;
		row.finished(ReportOutcome::Passed, millisecond(2500));
		timer.sleep(millisecond(2500)).await;
	});
	assert_eq!(tick_at_list(&run.record_list), [at(2500), at(3500)]);
}

#[test]
fn row_waiting_again_or_dropped_stops_the_clock() {
	let runner = ScriptedRunner::default();
	let run = paused_report_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		let again = session.report_row(label!("typos")).unwrap();
		again.started();
		again.waiting();
		timer.sleep(millisecond(1500)).await;
		let dropped = session.report_row(label!("clippy")).unwrap();
		dropped.started();
		drop(dropped);
		timer.sleep(millisecond(1500)).await;
		again.finished(ReportOutcome::Skipped, Duration::ZERO);
	});
	assert_eq!(tick_at_list(&run.record_list), []);
	let waiting_count = run
		.record_list
		.iter()
		.filter(|record| {
			record.event
				== Event::ReportRowWaiting {
					label: label!("typos"),
				}
		})
		.count();
	assert_eq!(waiting_count, 2);
}

#[test]
fn row_attachments_before_any_phase_call_are_kept() {
	let runner = ScriptedRunner::default();
	let out = SharedBuffer::default();
	let shown = paused_report_tty(&runner, &out, async |session| {
		let row = session.report_row(label!("typos")).unwrap();
		assert_eq!(
			format!("{row:?}"),
			"ReportRowHandle { id: ReportRowId(TaskId(0)), .. }"
		);
		row.warn(prose!("slow"));
		row.error(prose!("bad"));
		row.info(vec![resource::label(label!("detail"))]);
		row.log_pointer(Path::new("/run/typos.log"));
		row.finished(ReportOutcome::Failed, millisecond(3));
	});
	let row_event_count = shown
		.run
		.record_list
		.iter()
		.filter(|record| record.task == Some(TaskId(0)))
		.count();
	assert_eq!(row_event_count, 6);
	assert!(shown.run_log.contains("KO typos 3ms\n"));
	assert!(shown.run_log.contains("log: /run/typos.log\n"));
}

#[test]
fn last_row_state_is_drawn_without_waiting_for_the_next_tick() {
	let runner = ScriptedRunner::default();
	let screen = AwaitedScreen::default();
	let run = paused_report_on(&runner, &screen, async |session| {
		let first = session.report_row(label!("typos")).unwrap();
		let second = session.report_row(label!("clippy")).unwrap();
		screen.wait_for("WAIT clippy");
		first.finished(ReportOutcome::Skipped, Duration::ZERO);
		second.finished(ReportOutcome::Skipped, Duration::ZERO);
	});
	assert_eq!(tick_at_list(&run.record_list), []);
}

#[test]
fn started_rows_are_drawn_while_the_body_blocks_its_thread() {
	let runner = ScriptedRunner::default();
	let screen = AwaitedScreen::default();
	let run = paused_report_on(&runner, &screen, async |session| {
		let row_list = [label!("typos"), label!("clippy"), label!("taplo")]
			.map(|label| session.report_row(label).unwrap());
		for row in &row_list {
			row.started();
		}
		screen.wait_for("RUN taplo");
	});
	assert_eq!(tick_at_list(&run.record_list), []);
}

#[test]
#[should_panic(expected = "body failed")]
fn panicking_body_ends_the_report_session() {
	let runner = ScriptedRunner::default();
	let _run = paused_report_session(&runner, async |session| {
		let _row = session.report_row(label!("typos")).unwrap();
		assert!(session.proceed().is_err(), "body failed");
	});
}
