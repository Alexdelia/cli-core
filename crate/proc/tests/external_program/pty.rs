use std::cell::Cell;
use std::fs::File;
use std::os::fd::AsRawFd as _;
use std::time::Duration;

use clock::SystemClock;
use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};

use proc::test_support::debug_record::debug_list;
use proc::test_support::pty_refusing_runner::PtyRefusingRunner;
use proc::test_support::terminal_program::terminal_program;
use proc::{End, Runner as _, SpawnErrorKind};
use ui::{ChildExit, ChildLine, Event, Record, Stream, TaskOutcome, TerminalSize, label};

use crate::real_session::{
	PIPE_PROBE, REAL, bash, current_thread_runtime, live_size, output_list, partial_list,
	real_live_session, real_terminal_session, real_terminal_session_on, run_task_debug_list,
};

const START_POLL: Duration = Duration::from_millis(10);
const WELL_UNDER_GRACE: Duration = Duration::from_secs(2);

fn line(text: &str) -> ChildLine {
	ChildLine::new(text)
}

fn pty_text(size: Option<TerminalSize>, script: &str) -> String {
	let run = real_terminal_session(size, async |session| {
		session.run(label!("bash"), None, bash(script)).await
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
	output_list(&run.record_list)
		.into_iter()
		.fold(String::new(), |mut text, (_, line)| {
			text.push_str(&String::from_utf8_lossy(line.as_bytes()));
			text.push('\n');
			text
		})
}

#[test]
fn pty_child_sees_a_terminal() {
	let run = real_terminal_session(None, async |session| {
		let program = bash("[ -t 1 ] && printf '\\033[31mred\\033[0m\\n'");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(
		output_list(&run.record_list),
		[(Stream::Stdout, line("\x1b[31mred\x1b[0m"))]
	);
	assert_eq!(run.task_log("bash"), "red\n");
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
}

#[test]
fn pty_size_follows_terminal() {
	let size = TerminalSize {
		rows: 30,
		cols: 100,
	};
	assert_eq!(pty_text(Some(size), "stty size <&1"), "30 100\n");
	assert_eq!(pty_text(None, "stty size <&1"), "24 80\n");
}

#[test]
fn pty_merges_stderr() {
	let run = real_terminal_session(None, async |session| {
		let program = bash("echo out; echo err >&2; printf tail >&2");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(
		output_list(&run.record_list),
		[
			(Stream::Stdout, line("out")),
			(Stream::Stdout, line("err")),
			(Stream::Stdout, line("tail")),
		]
	);
}

#[test]
fn pty_exit_code_kept() {
	let run = real_terminal_session(None, async |session| {
		let program = bash("[ -t 2 ] && exit 3");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(3))));
	assert_eq!(run.value.outcome, TaskOutcome::Failed);
}

#[test]
fn pty_keeps_every_line_written_before_exit() {
	let stdout = pty_text(None, "seq 3000");
	let expected = (1_u32..=3000).fold(String::new(), |mut text, number| {
		text.push_str(&number.to_string());
		text.push('\n');
		text
	});
	assert_eq!(stdout, expected);
}

#[test]
fn pty_leftover_group_member_is_stopped_after_exit() {
	let run = real_terminal_session(None, async |session| {
		let program = bash("sleep 100 & echo started");
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(
		output_list(&run.record_list),
		[(Stream::Stdout, line("started"))]
	);
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
	assert!(run.elapsed < WELL_UNDER_GRACE);
}

#[test]
fn pty_open_failure_falls_back_to_pipe_set() {
	let run = real_terminal_session_on(&PtyRefusingRunner::default(), None, async |session| {
		let program = bash(PIPE_PROBE);
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(
		output_list(&run.record_list),
		[
			(Stream::Stdout, line("pipe")),
			(Stream::Stdout, line("unpaged")),
		]
	);
	let fallback_list: Vec<String> = debug_list(&run.record_list)
		.into_iter()
		.filter(|entry| entry.0 == "proc::real::runner")
		.map(|(_, message)| message)
		.collect();
	assert_eq!(fallback_list.len(), 1, "{fallback_list:?}");
	assert!(fallback_list[0].starts_with("cannot open a pseudo-terminal"));
}

#[test]
fn pty_open_failure_without_a_free_fd_is_other() {
	let runtime = current_thread_runtime();
	let _entered = runtime.enter();
	let clock = SystemClock::start();
	let program = terminal_program(bash("echo never"));
	let lowest_free_fd = u64::try_from(File::open("/dev/null").unwrap().as_raw_fd()).unwrap();
	let hard_limit = getrlimit(Resource::Nofile).maximum;
	for spare_fd_count in 0..3 {
		setrlimit(
			Resource::Nofile,
			Rlimit {
				current: Some(lowest_free_fd + spare_fd_count),
				maximum: hard_limit,
			},
		)
		.unwrap();
		let error = REAL
			.spawn(&program, None, &clock)
			.err()
			.expect("spawn succeeded");
		assert_eq!(error.kind, SpawnErrorKind::Other);
		assert_eq!(error.source.raw_os_error(), Some(24_i32));
	}
}

fn live_record_list(script: &str) -> Vec<Record> {
	let run = real_live_session(live_size(), async |session| {
		session.run(label!("bash"), None, bash(script)).await
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
	run.record_list
}

fn live_output(script: &str) -> Vec<(Stream, ChildLine)> {
	output_list(&live_record_list(script))
}

fn child_event_list(record_list: &[Record]) -> Vec<Event> {
	record_list
		.iter()
		.map(|record| record.event.clone())
		.filter(|event| {
			matches!(
				event,
				Event::TaskOutput {
					line: _line,
					stream: _stream,
				} | Event::TaskPartial {
					line: _line,
					stream: _stream,
				}
			)
		})
		.collect()
}

#[test]
fn stderr_pty_keeps_stdout_a_pipe() {
	let run = real_live_session(live_size(), async |session| {
		let program =
			bash("[ -t 1 ] || echo data; [ -t 2 ] && echo shown >&2").capture_stdout_hidden();
		session.run(label!("bash"), None, program).await
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(finished.stdout, b"data\n");
	assert_eq!(
		output_list(&run.record_list),
		[(Stream::Stderr, line("shown"))]
	);
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
}

#[test]
fn pty_child_draws_color_and_progress() {
	let record_list = live_record_list(
		"[ -t 1 ] && printf '\\033[31mred\\033[0m\\n'; printf '1/2\\r'; sleep 0.1; \
		 printf '2/2\\r'; sleep 0.1; printf '\\rdone\\n'",
	);
	assert_eq!(
		output_list(&record_list),
		[
			(Stream::Stdout, line("\x1b[31mred\x1b[0m")),
			(Stream::Stdout, line("1/2\r2/2\r\rdone")),
		]
	);
	let frame_list = [(Stream::Stdout, line("1/2")), (Stream::Stdout, line("2/2"))];
	let allowed = [
		&frame_list[..0],
		&frame_list[..1],
		&frame_list[1..],
		&frame_list[..],
	];
	let shown = partial_list(&record_list);
	assert!(allowed.contains(&shown.as_slice()), "{shown:?}");
}

#[test]
fn pty_line_end_stays_newline() {
	assert_eq!(
		live_output("printf 'a\\nb\\n'"),
		[(Stream::Stdout, line("a")), (Stream::Stdout, line("b"))]
	);
}

#[test]
fn pty_partial_line_at_exit_becomes_a_line() {
	assert_eq!(
		child_event_list(&live_record_list("printf '50%%\\r'")),
		[
			Event::TaskPartial {
				stream: Stream::Stdout,
				line: line("50%"),
			},
			Event::TaskOutput {
				stream: Stream::Stdout,
				line: line("50%\r"),
			},
		]
	);
}

#[test]
fn pty_program_gets_cat_as_pager() {
	assert_eq!(
		live_output("echo \"$PAGER $GIT_PAGER $PSQL_PAGER $MANPAGER $GH_PAGER $SYSTEMD_PAGER\""),
		[(Stream::Stdout, line("cat cat cat cat cat cat"))]
	);
}

#[test]
fn pty_resize_reaches_the_child() {
	let resized = TerminalSize {
		rows: 30,
		cols: 100,
	};
	let tmp = tempfile::tempdir().unwrap();
	let started = tmp.path().join("started");
	let script = format!(
		"trap 'stty size <&1; resized=1' WINCH; : >'{}'; i=0; \
		 while [ -z \"$resized\" ] && [ $i -lt 100 ]; do printf '%d\\r' $i; sleep 0.05; \
		 i=$((i+1)); done; echo",
		started.display()
	);
	let size = live_size();
	let terminal = size.clone();
	let run = real_live_session(size, async |session| {
		let ended = Cell::new(false);
		let task = async {
			let finished = session.run(label!("bash"), None, bash(&script)).await;
			ended.set(true);
			finished
		};
		let resize_once_started = async {
			while !ended.get() {
				if started.exists() {
					terminal.set(Some(resized));
					return;
				}
				session.clock().sleep(START_POLL).await;
			}
		};
		let (finished, ()) = tokio::join!(task, resize_once_started);
		finished
	});
	let finished = run.value.unwrap();
	assert_eq!(finished.end, End::Exited(Some(ChildExit::Code(0))));
	assert_eq!(run_task_debug_list(&run.record_list), Vec::<String>::new());
	let line_list = output_list(&run.record_list);
	assert!(
		line_list
			.iter()
			.any(|entry| entry.1.as_bytes().ends_with(b"30 100")),
		"{line_list:?}"
	);
}
