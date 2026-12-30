use std::fs;
use std::io::{self, Write};
use std::path::Path;

use ui::{Stream, TaskId, TaskOutcome, label};

use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::{paused_session, paused_session_with_event_opener};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use crate::test_support::session_script::program;

fn printing(text: &str) -> ScriptedChild {
	ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &[text])
		.exit(millisecond(0), Some(ui::ChildExit::Code(0)))
}

#[test]
fn tasks_sharing_a_label_have_their_own_log_path() {
	let runner = ScriptedRunner::default()
		.child(&["tool"], printing("first"))
		.child(&["tool"], printing("second"));
	let run = paused_session(&runner, async |session| {
		let mut log_list = Vec::new();
		for _ in 0_u8..2 {
			let finished = session
				.run(label!("tool"), None, program("tool"))
				.await
				.unwrap();
			let path = session.log_path(finished.id).await.unwrap();
			let text = fs::read_to_string(&path).unwrap();
			log_list.push((
				path.strip_prefix(session.run_dir()).unwrap().to_path_buf(),
				text,
			));
		}
		log_list
	});
	assert_eq!(
		run.end.value,
		[
			("tool.log".into(), "first\n".to_owned()),
			("tool-2.log".into(), "second\n".to_owned()),
		]
	);
}

#[test]
fn log_path_of_a_running_task_holds_every_line_sent_so_far() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let task = session.task(label!("check"), None).unwrap();
		let silent = session.log_path(task.id()).await;
		task.output(Stream::Stdout, "one\ntwo\n");
		let path = session.log_path(task.id()).await.unwrap();
		let text = fs::read_to_string(&path).unwrap();
		let _finished = task.finish(TaskOutcome::Passed);
		(silent, text)
	});
	assert_eq!(run.end.value, (None, "one\ntwo\n".to_owned()));
}

#[test]
fn unknown_task_has_no_log_path() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| session.log_path(TaskId(9)).await);
	assert_eq!(run.end.value, None);
}

#[test]
fn run_dir_is_the_absolute_directory_of_the_session() {
	let runner = ScriptedRunner::default();
	let run = paused_session(&runner, async |session| {
		let run_dir = session.run_dir();
		(
			run_dir.is_absolute(),
			run_dir.join("events.jsonl").is_file(),
			session.has_log(),
		)
	});
	assert_eq!(run.end.value, (true, true, true));
}

#[test]
fn session_whose_log_was_refused_has_none() {
	let runner = ScriptedRunner::default();
	let refused = |_: &Path| -> io::Result<Box<dyn Write + Send>> {
		Err(io::ErrorKind::PermissionDenied.into())
	};
	let run =
		paused_session_with_event_opener(&runner, &refused, async |session| session.has_log());
	assert!(!run.unwrap().value);
}
