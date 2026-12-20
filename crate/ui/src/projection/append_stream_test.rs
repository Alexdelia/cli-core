use super::{Append, Frame, Sink};
use crate::console::{Stdio, Terminal};
use crate::core_theme::THEME;
use crate::event::{Record, Stream, TaskOutcome};
use crate::layout::LineShape;
use crate::serializer::{Markup, Plain};
use crate::test_support::append_run::{append, log_append, run, text_list};
use crate::test_support::script;
use crate::test_support::shared_buffer::SharedBuffer;
use crate::test_support::solo::Solo;

fn last_frame(record_list: &[Record]) -> Vec<(Sink, String)> {
	let mut append = append(true, Sink::Stdout);
	let mut frame_list: Vec<Frame> = record_list
		.iter()
		.map(|record| append.apply(record))
		.collect();
	frame_list.pop().unwrap_or_default().0
}

#[test]
fn append_ignores_tick_and_debug() {
	let mut append = append(true, Sink::Stdout);
	append.feed(&[script::started(1, "build")]);
	assert_eq!(append.apply(&script::tick(1)), Frame::default());
	assert_eq!(append.apply(&script::debug()), Frame::default());
}

#[test]
fn append_shows_debug_on_stderr_when_asked() {
	let mut append =
		Solo::new(log_append(Box::new(Plain::new(&THEME)), true, Sink::Stdout).showing_debug(true));
	assert_eq!(
		append.apply(&script::debug()),
		Frame(vec![(Sink::Stderr, "debug: proc: spawned\n".to_owned())])
	);
}

#[test]
fn append_skipped_and_unknown_task() {
	let frame = run(
		&mut append(true, Sink::Stdout),
		&[
			script::finished(9, TaskOutcome::Passed, 1),
			script::started(1, "build"),
			script::finished(1, TaskOutcome::Skipped, 0),
		],
	);
	assert_eq!(frame, [(Sink::Stdout, "SKIP build 0ms\n".to_owned())]);
}

#[test]
fn append_finished_without_task_id_is_ignored() {
	let mut record = script::finished(1, TaskOutcome::Passed, 1);
	record.task = None;
	assert_eq!(
		run(&mut append(true, Sink::Stdout), &[record]),
		Vec::<(Sink, String)>::new()
	);
}

#[test]
fn error_and_warning_go_to_stderr() {
	assert_eq!(
		last_frame(&[script::error("broken")]),
		[(Sink::Stderr, "error: broken\n".to_owned())]
	);
	assert_eq!(
		text_list(&last_frame(&[script::warn("you are on branch main")])),
		["warning: you are on branch main"]
	);
}

#[test]
fn help_is_its_own_line() {
	let frame = last_frame(&[script::error_with_help(
		"no run of zzzz outside any worktree",
		"--any-worktree searches every worktree",
	)]);
	assert_eq!(
		text_list(&frame),
		[
			"error: no run of zzzz outside any worktree",
			"help: --any-worktree searches every worktree"
		]
	);
	assert!(frame.iter().all(|pair| pair.0 == Sink::Stderr));
}

#[test]
fn info_and_summary_line() {
	assert_eq!(text_list(&last_frame(&[script::info()])), ["info: docker"]);
	let summary = last_frame(&[
		script::started(1, "build"),
		script::finished(1, TaskOutcome::Failed, 5),
		script::summary(TaskOutcome::Failed, 4, 5, 62_000),
	]);
	assert_eq!(text_list(&summary), ["KO 4|1/5 1m 02s"]);
}

#[test]
fn run_log_keeps_error_inline() {
	let frame = run(
		&mut append(false, Sink::RunLog),
		&[
			script::info(),
			script::error("broken"),
			script::summary(TaskOutcome::Failed, 1, 2, 90),
		],
	);
	assert_eq!(
		frame,
		[
			(Sink::RunLog, "info: docker\n".to_owned()),
			(Sink::RunLog, "error: broken\n".to_owned()),
			(Sink::RunLog, "KO 1|0/2 90ms\n".to_owned()),
		]
	);
}

#[test]
fn markup_log_line_keeps_its_tag() {
	let record_list = [
		script::started_with(1, "build", &["cargo", "build"]),
		script::finished(1, TaskOutcome::Failed, 1250),
	];
	let mut markup = Solo::new(log_append(
		Box::new(Markup::new(&THEME)),
		true,
		Sink::Stdout,
	));
	let mut plain = append(true, Sink::Stdout);
	assert_eq!(
		text_list(&run(&mut markup, &record_list)),
		["{outcome}KO{/} {label}build{/} {command}cargo build{/} {duration}1s 250ms{/}"]
	);
	assert_eq!(
		text_list(&run(&mut plain, &record_list)),
		["KO build cargo build 1s 250ms"]
	);
}

#[test]
fn merged_pipe_keeps_record_order() {
	let merged = SharedBuffer::default();
	let mut stdio = Stdio::new(
		Box::new(merged.clone()),
		Box::new(merged.clone()),
		Terminal::default(),
	);
	let mut append = append(true, Sink::Stdout);
	for record in [
		script::started(1, "build"),
		script::finished(1, TaskOutcome::Passed, 1),
		script::error("broken"),
		script::started(2, "test"),
		script::finished(2, TaskOutcome::Passed, 2),
	] {
		for (sink, text) in append.apply(&record).0 {
			let stream = sink.console_stream().unwrap_or(Stream::Stdout);
			stdio.write_unflushed(stream, &text);
		}
	}
	stdio.flush().unwrap();
	assert_eq!(
		merged.text().unwrap(),
		"OK build 1ms\nerror: broken\nOK test 2ms\n"
	);
}

#[test]
fn terminal_shape_keeps_its_column() {
	let mut append = Solo::new(Append::new(
		Box::new(Plain::new(&THEME)),
		true,
		Sink::Stdout,
		LineShape::Terminal,
	));
	let frame = run(
		&mut append,
		&[
			script::started(1, "build"),
			script::output(1, "a"),
			script::finished(1, TaskOutcome::Failed, 1250),
			script::error_with_help("broken", "fix it"),
		],
	);
	let text = text_list(&frame);
	assert_eq!(text[0], "RUN  build");
	assert_eq!(text[1], "a");
	assert_eq!(text[3], "KO   build\t1s 250ms");
	assert_eq!(text[4..], ["error: broken", "  help: fix it"]);
}

#[test]
fn split_append_shapes_each_stream_on_its_own() {
	let mut append = Solo::new(Append::split(
		Box::new(Plain::new(&THEME)),
		Box::new(Plain::new(&THEME)),
		LineShape::Log,
		LineShape::Terminal,
	));
	let frame = run(
		&mut append,
		&[
			script::started(1, "build"),
			script::finished(1, TaskOutcome::Passed, 340),
			script::error_with_help("broken", "fix it"),
		],
	);
	assert_eq!(
		frame,
		[
			(Sink::Stdout, "OK build 340ms\n".to_owned()),
			(Sink::Stderr, "error: broken\n".to_owned()),
			(Sink::Stderr, "  help: fix it\n".to_owned()),
		]
	);
}
