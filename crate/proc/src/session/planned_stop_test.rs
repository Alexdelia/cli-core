use ui::{ChildExit, Event, Stream, TaskOutcome, label};

use super::run_hook::RunHook;
use super::session_handle::Session;
use crate::program::Program;
use crate::runner::{LocalFuture, Signal};
use crate::signal_source::Interrupt;
use crate::test_support::event_kind::is_task_finished;
use crate::test_support::paused_run::PausedRun;
use crate::test_support::paused_session::{paused_session, paused_session_interrupted};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::second::second;

const fn planned() -> bool {
	true
}

fn exiting(exit: Option<ChildExit>) -> ScriptedChild {
	ScriptedChild::default()
		.chunk(second(0), Stream::Stdout, &["working"])
		.exit(second(1), exit)
}

fn long_running() -> ScriptedChild {
	ScriptedChild::default()
		.chunk(second(0), Stream::Stdout, &["working"])
		.exit(second(60), Some(ChildExit::Code(0)))
}

fn served<'session>(
	session: &'session Session<'_>,
	planned_stop: &'session dyn Fn() -> bool,
) -> LocalFuture<'session, TaskOutcome> {
	Box::pin(async move {
		session
			.run_hooked(
				label!("serve"),
				None,
				Program::new("serve", "/"),
				RunHook {
					planned_stop,
					..RunHook::default()
				},
			)
			.await
			.unwrap()
			.outcome
	})
}

fn finished_list<T>(run: &PausedRun<T>) -> Vec<Event> {
	run.record_list
		.iter()
		.map(|record| record.event.clone())
		.filter(is_task_finished)
		.collect()
}

fn served_run(script: ScriptedChild, planned_stop: &dyn Fn() -> bool) -> PausedRun<TaskOutcome> {
	let runner = ScriptedRunner::default().child(&["serve"], script);
	paused_session(&runner, async |session| served(session, planned_stop).await)
}

fn finished(outcome: TaskOutcome, exit: Option<ChildExit>) -> Event {
	Event::TaskFinished {
		outcome,
		duration_ms: 1000,
		exit,
	}
}

#[test]
fn planned_stop_exiting_137_passes() {
	let exit = Some(ChildExit::Code(137));
	let run = served_run(exiting(exit), &planned);
	assert_eq!(run.end.value, TaskOutcome::Passed);
	assert_eq!(finished_list(&run), [finished(TaskOutcome::Passed, exit)]);
}

#[test]
fn unplanned_exit_137_fails() {
	let exit = Some(ChildExit::Code(137));
	let run = served_run(exiting(exit), &|| false);
	assert_eq!(run.end.value, TaskOutcome::Failed);
	assert_eq!(finished_list(&run), [finished(TaskOutcome::Failed, exit)]);
}

#[test]
fn planned_stop_ended_by_signal_passes() {
	let exit = Some(ChildExit::Signal(Signal::Kill.number()));
	let run = served_run(exiting(exit), &planned);
	assert_eq!(run.end.value, TaskOutcome::Passed);
	assert_eq!(finished_list(&run), [finished(TaskOutcome::Passed, exit)]);
}

#[test]
fn planned_stop_without_a_reported_exit_fails() {
	let run = served_run(exiting(None), &planned);
	assert_eq!(run.end.value, TaskOutcome::Failed);
	assert_eq!(finished_list(&run), [finished(TaskOutcome::Failed, None)]);
}

#[test]
fn cancelled_session_fails_a_planned_stop() {
	let runner = ScriptedRunner::default().child(&["serve"], long_running());
	let run = paused_session_interrupted(
		&runner,
		vec![(second(1), Interrupt::Terminate)],
		async |session| served(session, &planned).await,
	);
	assert_eq!(run.end.value, TaskOutcome::Failed);
	assert_eq!(run.end.interrupt, Some(Interrupt::Terminate));
	assert_eq!(
		finished_list(&run),
		[finished(
			TaskOutcome::Failed,
			Some(ChildExit::Signal(Signal::Terminate.number()))
		)]
	);
}
