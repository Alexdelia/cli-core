use crate::program::Wiring;
use crate::test_support::argv_program::program;
use crate::test_support::live_session::paused_live_session;
use crate::test_support::millisecond::millisecond;
use crate::test_support::pager_override::pager_override_list;
use crate::test_support::paused_session::{paused_session, paused_terminal_session};
use crate::test_support::run_task_script::exiting_at;
use crate::test_support::scripted_runner::ScriptedRunner;
use std::cell::RefCell;
use ui::test_support::size_handle::SizeHandle;
use ui::{EnvOverride, Event, Invocation, Record, TaskOutcome, TerminalSize, label};

#[test]
fn live_session_spawns_display_program_on_a_pty() {
	let size = TerminalSize {
		rows: 30,
		cols: 100,
	};
	let runner = ScriptedRunner::default().child(&["git", "log"], exiting_at(millisecond(10), 0));
	let run = paused_live_session(&runner, SizeHandle::new(Some(size)), async |session| {
		session
			.run(label!("git"), None, program(&["git", "log"]))
			.await
			.unwrap()
	});
	assert_eq!(run.run.end.value.outcome, TaskOutcome::Passed);
	let spawned_list = runner.spawned_list();
	assert_eq!(spawned_list.len(), 1);
	assert_eq!(spawned_list[0].0.wiring(), Wiring::Pty);
	assert_eq!(spawned_list[0].1, Some(size));
}

fn git_log_invocation(record_list: &[Record]) -> Vec<Invocation> {
	record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskStarted {
				command: _command,
				invocation,
				label: _label,
				transform: _transform,
			} = record.event.clone()
			{
				invocation
			} else {
				None
			}
		})
		.collect()
}

fn git_log(env: Vec<EnvOverride>) -> Invocation {
	Invocation {
		argv: vec!["git".to_owned(), "log".to_owned()],
		cwd: "/".to_owned(),
		env,
		env_cleared: false,
		env_removed: Vec::new(),
	}
}

#[test]
fn plain_session_spawns_display_program_on_pipe_set() {
	let runner = ScriptedRunner::default().child(&["git", "log"], exiting_at(millisecond(10), 0));
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("git"), None, program(&["git", "log"]))
			.await
			.unwrap()
	});
	let spawned_list = runner.spawned_list();
	assert_eq!(spawned_list[0].0.wiring(), Wiring::Pipe);
	assert_eq!(spawned_list[0].1, None);
	assert_eq!(git_log_invocation(&run.record_list), [git_log(Vec::new())]);
}

#[test]
fn env_clear_recorded() {
	let runner = ScriptedRunner::default().child(&["git", "log"], exiting_at(millisecond(10), 0));
	let run = paused_session(&runner, async |session| {
		let program = program(&["git", "log"]).env_clear().env("A", "1");
		session.run(label!("git"), None, program).await.unwrap()
	});
	let env = vec![EnvOverride {
		name: "A".to_owned(),
		value: Some("1".to_owned()),
	}];
	assert_eq!(
		git_log_invocation(&run.record_list),
		[Invocation {
			env_cleared: true,
			..git_log(env)
		}]
	);
}

#[test]
fn run_reporting_reports_the_spawned_pid_once() {
	let child = exiting_at(millisecond(10), 0).with_pid(4242);
	let runner = ScriptedRunner::default().child(&["git", "log"], child);
	let reported = RefCell::new(Vec::new());
	let report = |pid| reported.borrow_mut().push(pid);
	let run = paused_session(&runner, async |session| {
		session
			.run_reporting(label!("git"), None, program(&["git", "log"]), &report)
			.await
			.unwrap()
	});
	assert_eq!(run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(reported.into_inner(), [4242]);
}

#[test]
fn terminal_session_spawns_display_program_on_a_pty_whatever_its_size() {
	let size = TerminalSize {
		rows: 30,
		cols: 100,
	};
	for known in [Some(size), None] {
		let runner =
			ScriptedRunner::default().child(&["git", "log"], exiting_at(millisecond(10), 0));
		let run = paused_terminal_session(&runner, known, async |session| {
			session
				.run(label!("git"), None, program(&["git", "log"]))
				.await
				.unwrap()
		});
		let spawned_list = runner.spawned_list();
		assert_eq!(spawned_list[0].0.wiring(), Wiring::Pty);
		assert_eq!(spawned_list[0].1, known);
		assert_eq!(
			git_log_invocation(&run.record_list),
			[git_log(pager_override_list())]
		);
	}
}
