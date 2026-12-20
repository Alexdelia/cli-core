use crate::signal_source::Interrupt;
use crate::test_support::debug_record::debug_list;
use crate::test_support::paused_session::{
	paused_session, paused_session_held, paused_session_interrupted,
};
use crate::test_support::release_script::{error_list, not_released};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;
use crate::test_support::session_script::{long_running, program};
use crate::test_support::summary_outcome::summary_outcome;
use crate::test_support::test_guard::{ReleaseList, TestGuard};
use ui::{ChildExit, Record, TaskOutcome, label, prose};

fn release_record_list(record_list: &[Record]) -> Vec<String> {
	debug_list(record_list)
		.into_iter()
		.filter_map(|(target, message)| {
			(target == "proc::session::release_phase").then_some(message)
		})
		.collect()
}

#[test]
fn guards_release_in_reverse_order() {
	let runner = ScriptedRunner::default();
	let released = ReleaseList::default();
	let run = paused_session(&runner, async |session| {
		for label in [label!("network"), label!("container"), label!("lease")] {
			session.guard(Box::new(TestGuard::new(label, &released)));
		}
	});
	assert_eq!(
		*released.borrow(),
		[label!("lease"), label!("container"), label!("network")]
	);
	assert_eq!(error_list(&run.record_list), []);
	assert_eq!(summary_outcome(&run.record_list), Some(TaskOutcome::Passed));
	assert_eq!(run.end.outcome, TaskOutcome::Passed);
}

#[test]
fn guards_release_after_cancel() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running());
	let released = ReleaseList::default();
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Interrupt)],
		async |session| {
			session.guard(Box::new(TestGuard::new(label!("lease"), &released)));
			session.run(label!("serve"), None, program("serve")).await
		},
	);
	assert_eq!(*released.borrow(), [label!("lease")]);
	assert_eq!(error_list(&run.record_list), []);
	assert_eq!(run.end.interrupt, Some(Interrupt::Interrupt));
}

#[test]
fn guards_release_after_failed_body() {
	let failing = ScriptedChild::default().exit(second(1), Some(ChildExit::Code(1)));
	let runner = ScriptedRunner::default().child(&["build"], failing);
	let released = ReleaseList::default();
	let run = paused_session(&runner, async |session| {
		session.guard(Box::new(TestGuard::new(label!("network"), &released)));
		session.guard(Box::new(TestGuard::new(label!("lease"), &released)));
		session.run(label!("build"), None, program("build")).await
	});
	assert_eq!(run.end.value.unwrap().outcome, TaskOutcome::Failed);
	assert_eq!(*released.borrow(), [label!("lease"), label!("network")]);
	assert_eq!(error_list(&run.record_list), []);
	assert_eq!(run.end.outcome, TaskOutcome::Failed);
}

#[test]
fn guard_registered_during_release_is_released_next() {
	let runner = ScriptedRunner::default();
	let released = ReleaseList::default();
	let run = paused_session(&runner, async |session| {
		session.guard(Box::new(TestGuard::new(label!("network"), &released)));
		let volume = TestGuard::new(label!("volume"), &released);
		let container = TestGuard::new(label!("container"), &released).registering(volume);
		session.guard(Box::new(container));
	});
	assert_eq!(
		*released.borrow(),
		[label!("container"), label!("volume"), label!("network")]
	);
	assert_eq!(error_list(&run.record_list), []);
}

#[test]
fn guard_registered_during_a_cut_release_is_not_released() {
	let runner = ScriptedRunner::default().child(&["docker-stop"], long_running());
	let released = ReleaseList::default();
	let run = paused_session_held(
		&runner,
		vec![
			(second(1), Interrupt::Interrupt),
			(second(2), Interrupt::Interrupt),
		],
		async |session| {
			session.guard(Box::new(TestGuard::new(label!("network"), &released)));
			let volume = TestGuard::new(label!("volume"), &released);
			let container = TestGuard::new(label!("container"), &released)
				.registering(volume)
				.running(program("docker-stop"));
			session.guard(Box::new(container));
		},
	)
	.run;
	assert_eq!(*released.borrow(), [label!("container")]);
	assert_eq!(
		error_list(&run.record_list),
		[
			not_released(label!("container")),
			not_released(label!("volume")),
			not_released(label!("network")),
		]
	);
}

#[test]
fn each_release_writes_a_debug_record_with_its_result() {
	let runner = ScriptedRunner::default().child(&["docker-stop"], long_running());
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
			let lease = TestGuard::new(label!("lease"), &released)
				.failing(prose!("lease server unreachable"));
			session.guard(Box::new(lease));
			session.guard(Box::new(TestGuard::new(label!("volume"), &released)));
		},
	)
	.run;
	assert_eq!(
		release_record_list(&run.record_list),
		[
			"guard release guard=\"volume\" result=\"released\"",
			"guard release guard=\"lease\" result=\"failed\"",
			"guard release guard=\"container\" result=\"cancelled\"",
			"guard release guard=\"network\" result=\"cancelled\"",
		]
	);
}
