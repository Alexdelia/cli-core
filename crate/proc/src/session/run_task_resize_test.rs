use super::finished::Finished;
use crate::test_support::argv_program::program;
use crate::test_support::debug_record::debug_list;
use crate::test_support::live_session::{
	paused_live_session, paused_live_session_from_snapshot, paused_live_session_within,
};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_run::TtyRun;
use crate::test_support::run_task_script::{BUDGET_LIMIT, QUEUED_LINE, exiting_at};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use clock::{Clock as _, SystemClock};
use ui::test_support::run_input::at;
use ui::test_support::size_handle::SizeHandle;
use ui::{ChildExit, Event, Stream, TaskOutcome, TerminalSize, label, resource};

const INITIAL: TerminalSize = TerminalSize { rows: 24, cols: 80 };

const RESIZED: TerminalSize = TerminalSize {
	rows: 30,
	cols: 100,
};

fn chunk_every_sixty_ms(count: u64) -> ScriptedChild {
	(1..=count)
		.fold(ScriptedChild::default(), |script, index| {
			script.chunk(
				millisecond(index.saturating_mul(60)),
				Stream::Stdout,
				&[QUEUED_LINE],
			)
		})
		.exit(
			millisecond(count.saturating_add(1).saturating_mul(60)),
			Some(ChildExit::Code(0)),
		)
}

fn resized_while_running(script: &ScriptedChild) -> TtyRun<Finished> {
	let runner = ScriptedRunner::default().child(&["cargo"], script.clone());
	let size = SizeHandle::new(Some(INITIAL));
	let body_size = size.clone();
	paused_live_session_within(&runner, size, BUDGET_LIMIT, async |session| {
		let timer = SystemClock::at(at(0));
		let (finished, ()) = tokio::join!(
			session.run(label!("cargo"), None, program(&["cargo"])),
			async {
				timer.sleep(millisecond(100)).await;
				body_size.set(Some(RESIZED));
			}
		);
		finished.unwrap()
	})
}

#[test]
fn resize_reaches_a_running_child() {
	let script = chunk_every_sixty_ms(4);
	let run = resized_while_running(&script);
	assert_eq!(run.run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(script.resize_list(), [RESIZED]);
	assert!(
		run.run
			.record_list
			.iter()
			.any(|record| record.event == Event::Resized(RESIZED))
	);
}

#[test]
fn failed_resize_is_a_debug_record() {
	let script = chunk_every_sixty_ms(4).failing_resize();
	let run = resized_while_running(&script);
	assert_eq!(run.run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(script.resize_list(), [RESIZED]);
	assert_eq!(
		debug_list(&run.run.record_list),
		[(
			"proc::session::terminal_follow".to_owned(),
			"cannot resize the terminal: Inappropriate ioctl for device (os error 25)".to_owned()
		)]
	);
}

#[test]
fn spawn_uses_the_latest_size() {
	let runner = ScriptedRunner::default()
		.child(&["cargo"], exiting_at(millisecond(10), 0))
		.child(&["cargo"], exiting_at(millisecond(10), 0));
	let size = SizeHandle::new(Some(INITIAL));
	let body_size = size.clone();
	let _tty = paused_live_session(&runner, size, async |session| {
		let _finished = session
			.run(label!("cargo"), None, program(&["cargo"]))
			.await
			.unwrap();
		session.clock().sleep(millisecond(100)).await;
		body_size.set(Some(RESIZED));
		session.info(None, vec![resource::label(label!("resized"))]);
		session.flushed().await;
		session
			.run(label!("cargo"), None, program(&["cargo"]))
			.await
			.unwrap()
	});
	let spawned_list = runner.spawned_list();
	assert_eq!(spawned_list[0].1, Some(INITIAL));
	assert_eq!(spawned_list[1].1, Some(RESIZED));
}

#[test]
fn spawn_uses_the_size_the_log_opened_with() {
	let runner = ScriptedRunner::default().child(&["cargo"], exiting_at(millisecond(10), 0));
	let size = SizeHandle::new(Some(RESIZED));
	let run = paused_live_session_from_snapshot(&runner, INITIAL, size, async |session| {
		session
			.run(label!("cargo"), None, program(&["cargo"]))
			.await
			.unwrap()
	});
	assert_eq!(run.run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(runner.spawned_list()[0].1, Some(RESIZED));
	assert!(
		!run.run
			.record_list
			.iter()
			.any(|record| matches!(record.event, Event::Resized(_)))
	);
}
