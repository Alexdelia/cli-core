use std::cell::RefCell;
use std::fs::{self, Permissions};
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::time::Duration;

use clock::{Clock as _, SystemClock};
use jiff::Timestamp;
use tokio::time::advance;
use ui::test_support::run_input::at;
use ui::test_support::size_handle::SizeHandle;
use ui::{
	ChildExit, ChildLine, EnvOverride, Event, Invocation, Notice, Record, Stream, TaskOutcome,
	TerminalSize, TransformId, label, prose, resource,
};

use super::finished::{End, Finished};
use super::run_hook::RunHook;
use crate::error::ProcError;
use crate::program::{Program, Wiring};
use crate::runner::{Signal, SpawnError, SpawnErrorKind};
use crate::test_support::debug_record::{debug_list, debug_message_list};
use crate::test_support::event_kind::{
	is_summary, is_task_finished, is_task_output, is_task_partial, is_task_started,
};
use crate::test_support::live_session::{
	paused_live_session, paused_live_session_from_snapshot, paused_live_session_within,
};
use crate::test_support::pager_override::pager_override_list;
use crate::test_support::paused_run::TtyRun;
use crate::test_support::paused_session::{
	paused_session, paused_session_held_within, paused_terminal_session,
};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;

const KILL_AFTER_GRACE: &str = "killing the process group cause=\"grace expired\"";
const STOPPED: &str = "stopped reading output held after exit";
const QUEUED_LINE: &str = "abcdef";
const QUEUED_CHUNK_COST: usize = QUEUED_LINE.len() + size_of::<ChildLine>();
const BUDGET_LIMIT: usize = QUEUED_CHUNK_COST.saturating_add(QUEUED_CHUNK_COST.div_euclid(2));
const QUEUED_CHUNK_COUNT: usize = 5;
const INITIAL: TerminalSize = TerminalSize { rows: 24, cols: 80 };
const RESIZED: TerminalSize = TerminalSize {
	rows: 30,
	cols: 100,
};

fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}

fn program(argv: &[&str]) -> Program {
	Program::new(argv[0], "/").arg_list(&argv[1..])
}

fn at_list(record_list: &[Record], wanted: impl Fn(&Event) -> bool) -> Vec<Timestamp> {
	record_list
		.iter()
		.filter(|record| wanted(&record.event))
		.map(|record| record.at)
		.collect()
}

fn finished_event(record_list: &[Record]) -> Event {
	record_list
		.iter()
		.map(|record| record.event.clone())
		.find(is_task_finished)
		.unwrap()
}

fn exiting_at(offset: Duration, code: i32) -> ScriptedChild {
	ScriptedChild::default().exit(offset, Some(ChildExit::Code(code)))
}

fn missing_spawn_error(source: io::Error) -> SpawnError {
	SpawnError {
		kind: SpawnErrorKind::NotFound,
		source,
	}
}

#[test]
fn tick_after_silence() {
	let child = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.chunk(millisecond(200), Stream::Stdout, &["b"])
		.exit(millisecond(200), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["build"], child);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		at_list(&run.record_list, |event| *event == Event::Tick),
		[at(50)]
	);
	assert_eq!(at_list(&run.record_list, is_task_output), [at(0), at(200)]);
}

#[test]
fn no_tick_without_output() {
	let runner = ScriptedRunner::default().child(&["build"], exiting_at(millisecond(200), 0));
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		at_list(&run.record_list, |event| *event == Event::Tick),
		Vec::<Timestamp>::new()
	);
}

#[test]
fn duration_spans_spawn_to_exit() {
	let script = exiting_at(millisecond(1250), 0);
	let runner = ScriptedRunner::default().child(&["build"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		finished_event(&run.record_list),
		Event::TaskFinished {
			outcome: TaskOutcome::Passed,
			duration_ms: 1250,
			exit: Some(ChildExit::Code(0)),
		}
	);
	assert_eq!(run.end.value.outcome, TaskOutcome::Passed);
	assert_eq!(run.end.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(script.signal_list(), Vec::<(Duration, Signal)>::new());
}

#[test]
fn capture_returns_each_stdout_line_with_newline() {
	let script = || {
		ScriptedChild::default()
			.chunk(millisecond(0), Stream::Stdout, &["a", "b"])
			.chunk(millisecond(10), Stream::Stderr, &["e"])
			.chunk(millisecond(20), Stream::Stdout, &["c"])
			.exit(millisecond(30), Some(ChildExit::Code(0)))
	};
	let runner = ScriptedRunner::default()
		.child(&["git", "rev-parse"], script())
		.child(&["git", "rev-parse"], script());
	let run = paused_session(&runner, async |session| {
		let captured = program(&["git", "rev-parse"]).capture_stdout();
		(
			session.run(label!("git"), None, captured).await.unwrap(),
			session
				.run(label!("git"), None, program(&["git", "rev-parse"]))
				.await
				.unwrap(),
		)
	});
	let (captured, streamed) = run.end.value;
	assert_eq!(captured.stdout, b"a\nb\nc\n");
	assert_eq!(streamed.stdout, Vec::<u8>::new());
}

#[test]
fn separate_stderr_capture_keeps_the_streams_apart() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.chunk(millisecond(10), Stream::Stderr, &["e1", "e2"])
		.chunk(millisecond(20), Stream::Stdout, &["c"])
		.exit(millisecond(30), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["rustfmt", "--check"], script);
	let run = paused_session(&runner, async |session| {
		let apart = program(&["rustfmt", "--check"])
			.capture_stdout()
			.capture_stderr_apart();
		session.run(label!("rustfmt"), None, apart).await.unwrap()
	});
	assert_eq!(run.end.value.stdout, b"a\nc\n");
	assert_eq!(run.end.value.stderr, b"e1\ne2\n");
}

#[test]
fn stderr_is_not_kept_unless_asked_apart() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stderr, &["warning"])
		.exit(millisecond(10), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["cargo", "build"], script);
	let run = paused_session(&runner, async |session| {
		let plain = program(&["cargo", "build"]).capture_stdout();
		session.run(label!("cargo"), None, plain).await.unwrap()
	});
	assert_eq!(run.end.value.stderr, Vec::<u8>::new());
}

#[test]
fn hidden_capture_keeps_stdout_out_of_the_log() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["{\"reason\":\"x\"}"])
		.chunk(millisecond(10), Stream::Stderr, &["warning"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["cargo", "build"], script);
	let run = paused_session(&runner, async |session| {
		let hidden = program(&["cargo", "build"]).capture_stdout_hidden();
		session.run(label!("cargo"), None, hidden).await.unwrap()
	});
	assert_eq!(run.end.value.stdout, b"{\"reason\":\"x\"}\n");
	let output_list: Vec<(Stream, ChildLine)> = run
		.record_list
		.iter()
		.filter_map(|record| {
			if let Event::TaskOutput { stream, line } = record.event.clone() {
				Some((stream, line))
			} else {
				None
			}
		})
		.collect();
	assert_eq!(output_list, [(Stream::Stderr, ChildLine::new("warning"))]);
}

fn task_event_list(record_list: &[Record]) -> Vec<(Timestamp, Event)> {
	record_list
		.iter()
		.filter(|record| is_task_output(&record.event) || is_task_partial(&record.event))
		.map(|record| (record.at, record.event.clone()))
		.collect()
}

fn output(stream: Stream, text: &str) -> Event {
	Event::TaskOutput {
		stream,
		line: ChildLine::new(text),
	}
}

fn partial(stream: Stream, text: &str) -> Event {
	Event::TaskPartial {
		stream,
		line: ChildLine::new(text),
	}
}

#[test]
fn partial_recorded_as_task_partial() {
	let script = ScriptedChild::default()
		.chunk(millisecond(10), Stream::Stdout, &["a"])
		.partial(millisecond(10), Stream::Stdout, "1/8")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["cargo", "build"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("cargo"), None, program(&["cargo", "build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		task_event_list(&run.record_list),
		[
			(at(10), output(Stream::Stdout, "a")),
			(at(10), partial(Stream::Stdout, "1/8")),
		]
	);
}

#[test]
fn chunk_line_recorded_before_its_partial() {
	let script = ScriptedChild::default()
		.chunk_with_partial(millisecond(10), Stream::Stdout, &["a", "b"], "1/8")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["cargo", "build"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("cargo"), None, program(&["cargo", "build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		task_event_list(&run.record_list),
		[
			(at(10), output(Stream::Stdout, "a")),
			(at(10), output(Stream::Stdout, "b")),
			(at(10), partial(Stream::Stdout, "1/8")),
		]
	);
}

#[test]
fn hidden_stdout_sends_no_partial() {
	let script = ScriptedChild::default()
		.partial(millisecond(0), Stream::Stdout, "1/8")
		.partial(millisecond(10), Stream::Stderr, "2/8")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["cargo", "build"], script);
	let run = paused_session(&runner, async |session| {
		let hidden = program(&["cargo", "build"]).capture_stdout_hidden();
		session.run(label!("cargo"), None, hidden).await.unwrap()
	});
	assert_eq!(
		task_event_list(&run.record_list),
		[(at(10), partial(Stream::Stderr, "2/8"))]
	);
}

#[test]
fn captured_stdout_excludes_partial() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.partial(millisecond(0), Stream::Stdout, "1/8")
		.exit(millisecond(10), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["git", "rev-parse"], script);
	let run = paused_session(&runner, async |session| {
		let captured = program(&["git", "rev-parse"]).capture_stdout();
		session.run(label!("git"), None, captured).await.unwrap()
	});
	assert_eq!(run.end.value.stdout, b"a\n");
	assert_eq!(
		task_event_list(&run.record_list),
		[
			(at(0), output(Stream::Stdout, "a")),
			(at(0), partial(Stream::Stdout, "1/8")),
		]
	);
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
		}),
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
			Event::Summary {
				failed: None,
				outcome: TaskOutcome::Failed,
				passed: 0,
				total: 1,
				duration_ms: 0,
			},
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
fn task_start_does_not_advance_paused_time() {
	let runner = ScriptedRunner::default()
		.child(&["a"], exiting_at(millisecond(0), 0))
		.child(&["b"], exiting_at(millisecond(0), 0));
	let run = paused_session(&runner, async |session| {
		let timer = SystemClock::at(at(0));
		tokio::join!(timer.sleep(millisecond(5000)), async {
			let _first = session
				.run(label!("a"), None, program(&["a"]))
				.await
				.unwrap();
			let _second = session
				.run(label!("b"), None, program(&["b"]))
				.await
				.unwrap();
		});
	});
	assert_eq!(at_list(&run.record_list, is_task_started), [at(0), at(0)]);
	assert_eq!(at_list(&run.record_list, is_summary), [at(5000)]);
}

fn finished_at(record_list: &[Record]) -> Vec<Timestamp> {
	at_list(record_list, is_task_finished)
}

#[test]
fn leftover_output_is_terminated_then_killed_after_grace() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.chunk(millisecond(10_000), Stream::Stdout, &["late"]);
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("serve"), None, program(&["serve"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(
		finished_event(&run.record_list),
		Event::TaskFinished {
			outcome: TaskOutcome::Passed,
			duration_ms: 100,
			exit: Some(ChildExit::Code(0)),
		}
	);
	assert_eq!(finished_at(&run.record_list), [at(5200)]);
	assert_eq!(at_list(&run.record_list, is_task_output), [at(0)]);
	assert_eq!(
		at_list(&run.record_list, |event| *event == Event::Tick),
		[at(50), at(1000), at(2000), at(3000), at(4000), at(5000)]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED]
	);
}

#[test]
fn held_output_stops_reading_100ms_after_kill() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open();
	let runner = ScriptedRunner::default().child(&["adb"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("adb"), None, program(&["adb"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(finished_at(&run.record_list), [at(5200)]);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED]
	);
}

#[test]
fn output_flood_after_exit_does_not_starve_the_grace() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.flooding_until(millisecond(5600));
	let runner = ScriptedRunner::default().child(&["yes"], script.clone());
	let run = paused_session(&runner, async |session| {
		let advancer = tokio::spawn(async {
			loop {
				advance(millisecond(100)).await;
			}
		});
		let finished = session
			.run(label!("yes"), None, program(&["yes"]))
			.await
			.unwrap();
		advancer.abort();
		finished
	});
	assert_eq!(
		script.signal_list(),
		[
			(millisecond(100), Signal::Terminate),
			(millisecond(5100), Signal::Kill)
		]
	);
	assert_eq!(
		debug_message_list(&run.record_list),
		[KILL_AFTER_GRACE, STOPPED]
	);
}

#[test]
fn terminate_to_a_gone_group_arms_no_kill() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(0)))
		.holding_output_open()
		.with_group_gone();
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("serve"), None, program(&["serve"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[(millisecond(100), Signal::Terminate)]
	);
	assert_eq!(finished_at(&run.record_list), [at(5200)]);
	assert_eq!(
		debug_message_list(&run.record_list),
		[
			"cannot send Terminate to the process group: No such process (os error 3)",
			STOPPED
		]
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
fn output_closing_within_grace_is_kept_and_not_killed() {
	let script = ScriptedChild::default()
		.exit(millisecond(100), Some(ChildExit::Code(1)))
		.chunk(millisecond(300), Stream::Stderr, &["late"]);
	let runner = ScriptedRunner::default().child(&["serve"], script.clone());
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("serve"), None, program(&["serve"]))
			.await
			.unwrap()
	});
	assert_eq!(
		script.signal_list(),
		[(millisecond(100), Signal::Terminate)]
	);
	assert_eq!(run.end.value.outcome, TaskOutcome::Failed);
	let late = Event::TaskOutput {
		stream: Stream::Stderr,
		line: ChildLine::new("late"),
	};
	assert_eq!(at_list(&run.record_list, |event| *event == late), [at(300)]);
	assert_eq!(at_list(&run.record_list, is_task_finished), [at(300)]);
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
fn read_failure_is_a_debug_record() {
	let script = ScriptedChild::default()
		.read_failure(millisecond(10), Stream::Stderr, "pipe broke")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["build"], script);
	let run = paused_session(&runner, async |session| {
		session
			.run(label!("build"), None, program(&["build"]))
			.await
			.unwrap()
	});
	assert_eq!(
		debug_list(&run.record_list),
		[(
			"proc::session::drive".to_owned(),
			"cannot read Stderr: pipe broke".to_owned()
		)]
	);
}

#[test]
fn reader_stops_reading_at_the_limit() {
	let script = (0..QUEUED_CHUNK_COUNT)
		.fold(ScriptedChild::default(), |script, _| {
			script.chunk(millisecond(0), Stream::Stdout, &[QUEUED_LINE])
		})
		.exit(millisecond(0), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["build"], script.clone());
	let held = paused_session_held_within(&runner, Vec::new(), BUDGET_LIMIT, async |session| {
		let timer = SystemClock::at(at(0));
		tokio::join!(
			session.run(label!("build"), None, program(&["build"])),
			async {
				timer.sleep(Duration::from_mins(1)).await;
				script.poll_count()
			}
		)
	});
	let (finished, polled_while_held) = held.run.end.value;
	assert_eq!(polled_while_held, 2);
	assert_eq!(finished.unwrap().outcome, TaskOutcome::Passed);
	assert_eq!(
		at_list(&held.run.record_list, is_task_output).len(),
		QUEUED_CHUNK_COUNT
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
			"proc::session::drive".to_owned(),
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

fn hooked_line_list(script: ScriptedChild) -> Vec<ChildLine> {
	let runner = ScriptedRunner::default().child(&["flutter", "run"], script);
	let seen = RefCell::new(Vec::new());
	let line = |line: &ChildLine| seen.borrow_mut().push(line.clone());
	let hook = RunHook {
		line: &line,
		..RunHook::default()
	};
	let _run = paused_session(&runner, async |session| {
		session
			.run_hooked(label!("flutter"), None, program(&["flutter", "run"]), hook)
			.await
			.unwrap()
	});
	seen.into_inner()
}

#[test]
fn hook_sees_each_complete_line() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.chunk(millisecond(10), Stream::Stdout, &["b"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	assert_eq!(
		hooked_line_list(script),
		[ChildLine::new("a"), ChildLine::new("b")]
	);
}

#[test]
fn stderr_lines_reach_only_the_stderr_hook() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["out"])
		.chunk(millisecond(10), Stream::Stderr, &["err"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	let runner = ScriptedRunner::default().child(&["flutter", "run"], script);
	let out_seen = RefCell::new(Vec::new());
	let err_seen = RefCell::new(Vec::new());
	let stdout_seen = |line: &ChildLine| out_seen.borrow_mut().push(line.clone());
	let stderr_seen = |line: &ChildLine| err_seen.borrow_mut().push(line.clone());
	let hook = RunHook {
		line: &stdout_seen,
		stderr_line: &stderr_seen,
		..RunHook::default()
	};
	let _run = paused_session(&runner, async |session| {
		session
			.run_hooked(label!("flutter"), None, program(&["flutter", "run"]), hook)
			.await
			.unwrap()
	});
	assert_eq!(out_seen.into_inner(), [ChildLine::new("out")]);
	assert_eq!(err_seen.into_inner(), [ChildLine::new("err")]);
}

#[test]
fn hook_skips_partial_line() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stdout, &["a"])
		.partial(millisecond(10), Stream::Stdout, "c")
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	assert_eq!(hooked_line_list(script), [ChildLine::new("a")]);
}

#[test]
fn hook_skips_stderr_line() {
	let script = ScriptedChild::default()
		.chunk(millisecond(0), Stream::Stderr, &["e"])
		.chunk(millisecond(10), Stream::Stdout, &["a"])
		.exit(millisecond(20), Some(ChildExit::Code(0)));
	assert_eq!(hooked_line_list(script), [ChildLine::new("a")]);
}
