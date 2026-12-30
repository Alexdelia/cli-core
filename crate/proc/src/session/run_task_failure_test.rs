use super::finished::{End, Finished};
use crate::error::ProcError;
use crate::program::Program;
use crate::runner::{SpawnError, SpawnErrorKind};
use crate::test_support::argv_program::program;
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::run_task_script::{exiting_at, finished_event};
use crate::test_support::scripted_runner::ScriptedRunner;
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use ui::{ChildExit, Event, Invocation, Notice, TaskOutcome, TransformId, label, prose, resource};

fn missing_spawn_error(source: io::Error) -> SpawnError {
	SpawnError {
		kind: SpawnErrorKind::NotFound,
		source,
	}
}

fn missing_started() -> Event {
	Event::TaskStarted {
		label: label!("missing"),
		command: None,
		transform: vec![TransformId::Default],
		invocation: Some(Invocation {
			argv: vec!["missing".to_owned(), "--flag".to_owned()],
			cwd: "/".to_owned(),
			env: Vec::new(),
			env_cleared: false,
			env_removed: Vec::new(),
		}),
	}
}

const fn failed_summary() -> Event {
	Event::Summary {
		cached: None,
		duration_ms: 0,
		failed: None,
		outcome: TaskOutcome::Failed,
		passed: 0,
		skipped: None,
		total: 1,
		waiting: 0,
	}
}

#[test]
fn spawn_failure_records_error_and_failed_task() {
	let source = io::Error::from(io::ErrorKind::NotFound);
	let expected_prose = prose!(
		"cannot run {}: {}",
		resource::command(&["missing", "--flag"]),
		resource::io_error(&source)
	);
	let failure = missing_spawn_error(source);
	let runner = ScriptedRunner::default().failure(&["missing", "--flag"], failure);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("missing"), None, program(&["missing", "--flag"]))
			.await
			.unwrap()
	});
	assert_eq!(
		run.end.value,
		Finished {
			id: ui::TaskId(0),
			outcome: TaskOutcome::Failed,
			end: End::SpawnFailed(SpawnErrorKind::NotFound),
			stderr: Vec::new(),
			stdout: Vec::new(),
		}
	);
	let event_list: Vec<Event> = run
		.record_list
		.into_iter()
		.map(|record| record.event)
		.collect();
	assert_eq!(
		event_list[1..],
		[
			missing_started(),
			Event::Error(expected_prose.into()),
			Event::TaskFinished {
				outcome: TaskOutcome::Failed,
				duration_ms: 0,
				exit: None,
			},
			failed_summary(),
		]
	);
}

#[test]
fn missing_cwd_is_reported_as_cwd() {
	let tmp = tempfile::tempdir().unwrap();
	let cwd = tmp.path().join("missing");
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(0), 0));
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, Program::new("build", &cwd))
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.end, End::SpawnFailed(SpawnErrorKind::Other));
	assert_eq!(runner.spawn_list(), Vec::<Vec<String>>::new());
	let expected_prose = prose!(
		"cannot enter {}: {}",
		resource::path::file(&cwd),
		resource::io_error(&io::Error::from_raw_os_error(2))
	);
	assert!(
		run.record_list
			.iter()
			.any(|record| record.event == Event::Error(expected_prose.clone().into()))
	);
	assert_eq!(
		finished_event(&run.record_list),
		Event::TaskFinished {
			outcome: TaskOutcome::Failed,
			duration_ms: 0,
			exit: None,
		}
	);
}

#[test]
fn unsearchable_cwd_is_reported_as_cwd() {
	let tmp = tempfile::tempdir().unwrap();
	let cwd = tmp.path().join("locked");
	fs::create_dir_all(&cwd).unwrap();
	fs::set_permissions(&cwd, Permissions::from_mode(0o600)).unwrap();
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(0), 0));
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, Program::new("build", &cwd))
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.end, End::SpawnFailed(SpawnErrorKind::Other));
	assert_eq!(runner.spawn_list(), Vec::<Vec<String>>::new());
	let expected_prose = prose!(
		"cannot enter {}: {}",
		resource::path::file(&cwd),
		resource::io_error(&io::Error::from_raw_os_error(13))
	);
	assert!(
		run.record_list
			.iter()
			.any(|record| record.event == Event::Error(expected_prose.clone().into()))
	);
}

#[test]
fn unrecorded_spawn_is_an_error_naming_argv() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("ghost"), None, program(&["ghost", "x"]))
			.await
	});
	assert_eq!(
		run.end.value,
		Err(ProcError::Unrecorded {
			argv: vec!["ghost".to_owned(), "x".to_owned()],
		})
	);
	let error_list: Vec<&Event> = run
		.record_list
		.iter()
		.map(|record| &record.event)
		.filter(|event| matches!(event, Event::Error(_)))
		.collect();
	assert_eq!(
		error_list,
		[&Event::Error(Notice::from(prose!(
			"no recorded run of {}",
			resource::command(&["ghost", "x"])
		)))]
	);
	assert_eq!(
		finished_event(&run.record_list),
		Event::TaskFinished {
			outcome: TaskOutcome::Failed,
			duration_ms: 0,
			exit: None,
		}
	);
}

#[test]
fn accepted_exit_passes_and_other_failure_fails() {
	let runner = ScriptedRunner::default()
		.child(&["merge"], exiting_at(millisecond(0), 1))
		.child(&["merge"], exiting_at(millisecond(0), 2));
	let run = paused_session(&runner, async |session| {
		let mut outcome_list = Vec::new();
		for _ in 0_u8..2_u8 {
			let finished = session
				.run(label!("merge"), None, program(&["merge"]).accept_exit(1))
				.await
				.unwrap();
			outcome_list.push((finished.outcome, finished.end));
		}
		outcome_list
	});
	assert_eq!(
		run.end.value,
		[
			(TaskOutcome::Passed, End::Exited(Some(ChildExit::Code(1)))),
			(TaskOutcome::Failed, End::Exited(Some(ChildExit::Code(2)))),
		]
	);
}
