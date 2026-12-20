use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::{
	paused_session, paused_session_held, paused_session_interrupted,
};
use crate::test_support::release_script::{error_list, not_released};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{finished_list, long_running, program};
use crate::test_support::summary_outcome::summary_outcome;
use crate::test_support::test_guard::{ReleaseList, TestGuard};
use std::time::Duration;
use ui::test_support::run_input::at;
use ui::{ChildExit, Event, TaskOutcome, label, prose, resource};

fn exiting_zero_after(delay: Duration) -> ScriptedChild {
	ScriptedChild::default().exit(delay, Some(ChildExit::Code(0)))
}

fn finished(outcome: TaskOutcome, duration_ms: u64, exit: ChildExit) -> Event {
	Event::TaskFinished {
		outcome,
		duration_ms,
		exit: Some(exit),
	}
}

#[test]
fn release_after_interrupt_runs_its_program() {
	let remove = exiting_zero_after(millisecond(500));
	let runner = ScriptedRunner::default()
		.child(&["serve"], long_running())
		.child(&["scratch-remove"], remove.clone());
	let released = ReleaseList::default();
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let guard =
				TestGuard::new(label!("scratch"), &released).running(program("scratch-remove"));
			session.guard(Box::new(guard));
			session.run(label!("serve"), None, program("serve")).await
		},
	);
	assert_eq!(remove.signal_list(), []);
	assert_eq!(
		finished_list(&run.record_list),
		[
			(
				at(1000),
				finished(
					TaskOutcome::Failed,
					1000,
					ChildExit::Signal(Signal::Interrupt.number())
				)
			),
			(
				at(1500),
				finished(TaskOutcome::Passed, 500, ChildExit::Code(0))
			),
		]
	);
	assert_eq!(error_list(&run.record_list), []);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
}

#[test]
fn failed_release_is_an_error_naming_it() {
	let runner = ScriptedRunner::default();
	let released = ReleaseList::default();
	let run = paused_session(&runner, async |session| {
		session.guard(Box::new(TestGuard::new(label!("network"), &released)));
		let lease =
			TestGuard::new(label!("lease"), &released).failing(prose!("lease server unreachable"));
		session.guard(Box::new(lease));
	});
	assert_eq!(*released.borrow(), [label!("lease"), label!("network")]);
	assert_eq!(
		error_list(&run.record_list),
		[
			prose!("cannot release {}", resource::label(label!("lease"))),
			prose!("lease server unreachable"),
		]
	);
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}

#[test]
fn second_interrupt_kills_release_program_and_names_the_rest() {
	let stop = long_running();
	let runner = ScriptedRunner::default()
		.child(&["serve"], long_running())
		.child(&["docker-stop"], stop.clone());
	let released = ReleaseList::default();
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| {
			session.guard(Box::new(TestGuard::new(label!("network"), &released)));
			let container =
				TestGuard::new(label!("container"), &released).running(program("docker-stop"));
			session.guard(Box::new(container));
			session.run(label!("serve"), None, program("serve")).await
		},
	)
	.run;
	assert_eq!(stop.signal_list(), [(second(2), Signal::Kill)]);
	assert_eq!(*released.borrow(), [label!("container")]);
	assert_eq!(
		finished_list(&run.record_list)[1],
		(
			at(2000),
			finished(
				TaskOutcome::Failed,
				1000,
				ChildExit::Signal(Signal::Kill.number())
			)
		)
	);
	assert_eq!(
		error_list(&run.record_list),
		[
			not_released(label!("container")),
			not_released(label!("network"))
		]
	);
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
}

#[test]
fn second_interrupt_before_release_phase_releases_nothing() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running().ignoring_interrupt());
	let released = ReleaseList::default();
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(millisecond(1500), Interrupt::Interrupt),
		],
		async |session| {
			session.guard(Box::new(TestGuard::new(label!("network"), &released)));
			session.guard(Box::new(TestGuard::new(label!("lease"), &released)));
			session.run(label!("serve"), None, program("serve")).await
		},
	)
	.run;
	assert_eq!(*released.borrow(), []);
	assert_eq!(
		error_list(&run.record_list),
		[
			not_released(label!("lease")),
			not_released(label!("network"))
		]
	);
}

#[test]
fn failure_before_second_interrupt_keeps_its_own_error() {
	let runner = ScriptedRunner::default().child(&["docker-stop"], long_running());
	let released = ReleaseList::default();
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| {
			let container =
				TestGuard::new(label!("container"), &released).running(program("docker-stop"));
			session.guard(Box::new(container));
			let lease = TestGuard::new(label!("lease"), &released)
				.failing(prose!("lease server unreachable"));
			session.guard(Box::new(lease));
		},
	)
	.run;
	assert_eq!(*released.borrow(), [label!("lease"), label!("container")]);
	assert_eq!(
		error_list(&run.record_list),
		[
			prose!("cannot release {}", resource::label(label!("lease"))),
			prose!("lease server unreachable"),
			not_released(label!("container")),
		]
	);
}

#[test]
fn first_interrupt_during_release_is_not_forwarded() {
	let stop = exiting_zero_after(second(2));
	let runner = ScriptedRunner::default().child(&["docker-stop"], stop.clone());
	let released = ReleaseList::default();
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			let container =
				TestGuard::new(label!("container"), &released).running(program("docker-stop"));
			session.guard(Box::new(container));
		},
	);
	assert_eq!(stop.signal_list(), []);
	assert_eq!(
		finished_list(&run.record_list),
		[(
			at(2000),
			finished(TaskOutcome::Passed, 2000, ChildExit::Code(0))
		)]
	);
	assert_eq!(error_list(&run.record_list), []);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}

#[test]
fn failed_release_fails_a_passing_session() {
	let runner = ScriptedRunner::default().child(&["build"], exiting_zero_after(second(1)));
	let released = ReleaseList::default();
	let run = paused_session(&runner, async |session| {
		let lease =
			TestGuard::new(label!("lease"), &released).failing(prose!("lease server unreachable"));
		session.guard(Box::new(lease));
		session.run(label!("build"), None, program("build")).await
	});
	assert_eq!(run.end.value.unwrap().outcome, TaskOutcome::Passed);
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Failed));
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}
