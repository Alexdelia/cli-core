use std::time::Duration;

use jiff::Timestamp;
use ui::test_support::run_input::at;
use ui::{ChildExit, Event, Label, Prose, Record, Stream, TaskOutcome, label, prose, resource};

use crate::program::Program;
use crate::runner::Signal;
use crate::signal_source::Interrupt;
use crate::test_support::debug_record::debug_list;
use crate::test_support::event_kind::is_task_finished;
use crate::test_support::paused_session::{
	paused_session, paused_session_held, paused_session_interrupted,
};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::summary_outcome::summary_outcome;
use crate::test_support::test_guard::{ReleaseList, TestGuard};

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}

fn program(name: &str) -> Program {
	Program::new(name, "/")
}

fn long_running() -> ScriptedChild {
	ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["working"])
		.exit(second(60), Some(ChildExit::Code(0)))
}

fn exiting_zero_after(delay: Duration) -> ScriptedChild {
	ScriptedChild::default().exit(delay, Some(ChildExit::Code(0)))
}

fn error_list(record_list: &[Record]) -> Vec<Prose> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::Error(notice) = record.event.clone() {
				Some(notice.prose)
			} else {
				None
			}
		})
		.collect()
}

fn finished_list(record_list: &[Record]) -> Vec<(Timestamp, Event)> {
	record_list
		.iter()
		.filter(|record| is_task_finished(&record.event))
		.map(|record| (record.at, record.event.clone()))
		.collect()
}

fn finished(outcome: TaskOutcome, duration_ms: u64, exit: ChildExit) -> Event {
	Event::TaskFinished {
		outcome,
		duration_ms,
		exit: Some(exit),
	}
}

fn not_released(label: Label) -> Prose {
	prose!("{} not released", resource::label(label))
}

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
