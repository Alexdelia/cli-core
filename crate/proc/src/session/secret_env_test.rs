use std::time::Duration;

use ui::{ChildExit, label};

use crate::program::Program;
use crate::test_support::event_kind::is_task_started;
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;

const SECRET: &str = "demo-value";

#[test]
fn secret_env_value_is_not_in_the_event_log() {
	let child = ScriptedChild::default().exit(Duration::from_millis(10), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["demo"], child);
	let run = paused_session(&runner, async |session| {
		let program = Program::new("demo", "/")
			.secret_env("DEMO_SECRET", SECRET)
			.env("DEMO_PUBLIC", "shown");
		session.run(label!("demo"), None, program).await.unwrap()
	});
	let logged = &run.event_text;
	assert!(logged.contains("DEMO_SECRET"), "{logged}");
	assert!(logged.contains("shown"), "{logged}");
	assert!(!logged.contains(SECRET), "{logged}");
	assert!(
		run.record_list
			.iter()
			.any(|record| is_task_started(&record.event))
	);
}
