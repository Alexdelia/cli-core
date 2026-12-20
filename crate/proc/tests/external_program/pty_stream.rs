use crate::child_line::line;
use crate::real_session::{
	bash, live_size, output_list, partial_list, real_live_session, run_task_debug_list,
};
use proc::End;
use std::cell::Cell;
use std::time::Duration;
use ui::{ChildExit, ChildLine, Event, Record, Stream, TerminalSize, label};

const START_POLL: Duration = Duration::from_millis(10);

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
