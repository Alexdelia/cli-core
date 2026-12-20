use crate::test_support::argv_program::program;
use crate::test_support::event_kind::{is_task_output, is_task_partial};
use crate::test_support::millisecond::millisecond;
use crate::test_support::paused_session::paused_session;
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use jiff::Timestamp;
use ui::test_support::run_input::at;
use ui::{ChildExit, ChildLine, Event, Record, Stream, label};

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
