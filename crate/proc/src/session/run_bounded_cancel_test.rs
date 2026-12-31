use std::time::Duration;

use ui::{TaskOutcome, label};

use super::{BoundedRun, RunBound, RunHook};
use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::{paused_session, paused_session_interrupted};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{long_running, program};

fn limited_run_interrupted(
	interrupt_list: Vec<(Duration, Interrupt)>,
	script: &ScriptedChild,
) -> PausedRun<BoundedRun> {
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	paused_session_interrupted(&runner, interrupt_list, async |session| {
		let bound = RunBound {
			limit: Some(second(2)),
			..RunBound::default()
		};
		session
			.run_bounded(label!("serve"), None, program("serve"), bound)
			.await
			.unwrap()
	})
}

#[test]
fn interrupt_before_the_limit_is_forwarded() {
	let script = long_running();
	let run = limited_run_interrupted(vec![(second(1), Interrupt::Interrupt)], &script);
	assert_eq!(script.signal_list(), [(second(1), Signal::Interrupt)]);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
}

#[test]
fn limit_passing_in_the_grace_of_an_interrupt_changes_nothing() {
	let script = long_running().ignoring_interrupt();
	let run = limited_run_interrupted(vec![(second(1), Interrupt::Interrupt)], &script);
	assert_eq!(
		script.signal_list(),
		[(second(1), Signal::Interrupt), (second(6), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, None);
}

#[test]
fn interrupt_in_the_grace_of_a_limit_wins() {
	let script = long_running().ignoring_terminate();
	let run = limited_run_interrupted(vec![(second(3), Interrupt::Interrupt)], &script);
	assert_eq!(
		script.signal_list(),
		[(second(2), Signal::Terminate), (second(7), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
}

#[test]
fn second_interrupt_in_the_grace_of_a_limit_kills_at_once() {
	let script = long_running().ignoring_terminate();
	let run = limited_run_interrupted(
		vec![
			(second(3), Interrupt::Interrupt),
			(second(4), Interrupt::Interrupt),
		],
		&script,
	);
	assert_eq!(
		script.signal_list(),
		[(second(2), Signal::Terminate), (second(4), Signal::Kill)]
	);
	assert_eq!(run.end.value.stop, None);
}

#[test]
fn session_cancel_wins_over_a_stop_due_at_the_same_time() {
	let script = long_running();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		let bound = RunBound {
			stopped: Some(Box::pin(async {
				session.clock().sleep(second(1)).await;
				session.cancel();
			})),
			..RunBound::default()
		};
		session
			.run_bounded(label!("serve"), None, program("serve"), bound)
			.await
			.unwrap()
	});
	assert_eq!(script.signal_list(), [(second(1), Signal::Terminate)]);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Failed);
}

#[test]
fn accepted_interrupt_in_the_grace_of_a_stop_passes() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running().ignoring_terminate());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(2), Interrupt::Interrupt)],
		async |session| {
			let accepted = |_| true;
			let bound = RunBound {
				hook: RunHook {
					accepted: &accepted,
					..RunHook::default()
				},
				stopped: Some(session.clock().sleep(second(1))),
				..RunBound::default()
			};
			session
				.run_bounded(label!("serve"), None, program("serve"), bound)
				.await
				.unwrap()
		},
	);
	assert_eq!(run.end.value.stop, None);
	assert_eq!(run.end.value.finished.outcome, TaskOutcome::Passed);
}
