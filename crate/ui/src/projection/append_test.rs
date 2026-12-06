use std::slice;

use super::{Append, Frame, Sink, TaskLog};
use crate::console::{Stdio, Terminal};
use crate::core_theme::THEME;
use crate::event::{Event, Notice, Record, Stream, TaskId, TaskOutcome};
use crate::layout::LineShape;
use crate::prose;
use crate::resource::secret;
use crate::serializer::{Markup, Plain, Serializer};
use crate::test_support::script;
use crate::test_support::shared_buffer::SharedBuffer;
use crate::test_support::solo::Solo;

fn log_append(serializer: Box<dyn Serializer>, split_stderr: bool, target: Sink) -> Append {
	Append::new(serializer, split_stderr, target, LineShape::Log)
}

fn append(split_stderr: bool, target: Sink) -> Solo<Append> {
	Solo::new(log_append(
		Box::new(Plain::new(&THEME)),
		split_stderr,
		target,
	))
}

fn run(append: &mut Solo<Append>, record_list: &[Record]) -> Vec<(Sink, String)> {
	record_list
		.iter()
		.flat_map(|record| append.apply(record).0)
		.collect()
}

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

fn text_list(frame: &[(Sink, String)]) -> Vec<&str> {
	frame
		.iter()
		.map(|pair| pair.1.trim_end_matches('\n'))
		.collect()
}

fn numbered(count: usize) -> Vec<String> {
	(1..=count).map(|index| format!("line {index}")).collect()
}

fn prefixed(line_list: &[String]) -> Vec<String> {
	line_list
		.iter()
		.map(|line| format!("build | {line}"))
		.collect()
}

fn failed_run(
	head_list: Vec<Record>,
	output_list: &[String],
) -> (tempfile::TempDir, Vec<(Sink, String)>) {
	let tmp = tempfile::tempdir().unwrap();
	let mut append = Solo::in_dir(
		log_append(Box::new(Plain::new(&THEME)), true, Sink::Stdout),
		tmp.path(),
	);
	let mut record_list = head_list;
	record_list.push(script::started_with(1, "build", &["cargo", "build"]));
	record_list.extend(output_list.iter().map(|text| script::output(1, text)));
	record_list.push(script::finished(1, TaskOutcome::Failed, 1250));
	let frame = run(&mut append, &record_list);
	(tmp, frame)
}

#[test]
fn passed_task_is_one_line_without_path() {
	let frame = run(
		&mut append(true, Sink::Stdout),
		&[
			script::started_with(1, "build", &["cargo", "build"]),
			script::output(1, "a"),
			script::output(1, "b"),
			script::output(1, "c"),
			script::finished(1, TaskOutcome::Passed, 340),
		],
	);
	assert_eq!(text_list(&frame), ["OK build cargo build 340ms"]);
}

#[test]
fn failure_block_order() {
	let line_list = numbered(3);
	let (tmp, frame) = failed_run(Vec::new(), &line_list);
	let pointer = format!("build = {}/build.log", tmp.path().display());
	let mut expected = vec!["build $ cargo build".to_owned()];
	expected.extend(prefixed(&line_list));
	expected.extend([pointer, "KO build cargo build 1s 250ms".to_owned()]);
	assert_eq!(text_list(&frame), expected);
	assert!(frame.iter().all(|pair| pair.0 == Sink::Stdout));
}

#[test]
fn failure_block_counts_each_cut_line() {
	let line_list = numbered(600);
	let (tmp, frame) = failed_run(Vec::new(), &line_list);
	let text = text_list(&frame);
	assert_eq!(text.len(), 503);
	assert_eq!(text[0], "build $ cargo build");
	assert_eq!(text[1], "build | line 101");
	assert_eq!(text[500], "build | line 600");
	assert_eq!(
		text[501],
		format!("build = {}/build.log 500/600", tmp.path().display())
	);
	assert_eq!(text[502], "KO build cargo build 1s 250ms");
}

#[test]
fn failure_without_output_is_the_line_only() {
	let frame = run(
		&mut append(true, Sink::Stdout),
		&[
			script::started(1, "build"),
			script::finished(1, TaskOutcome::Failed, 5),
		],
	);
	assert_eq!(text_list(&frame), ["KO build 5ms"]);
}

#[test]
fn failure_block_ignores_the_window() {
	let line_list = numbered(7);
	let (_tmp, frame) = failed_run(vec![script::run_started(Some((3, 80)))], &line_list);
	assert_eq!(text_list(&frame)[1..8], prefixed(&line_list));
}

#[test]
fn label_equal_to_the_program_is_left_out_of_the_task_line_only() {
	let frame = run(
		&mut append(true, Sink::Stdout),
		&[
			script::started_with(1, "sh", &["sh", "-c", "x"]),
			script::output(1, "boom"),
			script::finished(1, TaskOutcome::Failed, 2),
		],
	);
	let text = text_list(&frame);
	assert_eq!(text[0], "sh $ sh -c x");
	assert_eq!(text[1], "sh | boom");
	assert_eq!(text[3], "KO sh -c x 2ms");
}

#[test]
fn log_line_is_never_cut() {
	let long = "x".repeat(500);
	let (_tmp, frame) = failed_run(
		vec![script::run_started(Some((3, 80)))],
		slice::from_ref(&long),
	);
	assert_eq!(text_list(&frame)[1], format!("build | {long}"));
}

#[test]
fn log_never_carries_escape_byte() {
	let mut append = append(true, Sink::Stdout);
	let frame = run(
		&mut append,
		&[
			script::started(1, "build"),
			script::output_byte_record(1, b"\x1b[31mred\x1bPq#0\x1b\\dcs \xc2\x9b31mcsi"),
			script::finished(1, TaskOutcome::Failed, 5),
		],
	);
	let text: String = frame.into_iter().map(|(_, text)| text).collect();
	assert!(text.contains("build | red"), "{text:?}");
	assert!(
		!text.contains('\x1b') && !text.contains('\u{9b}'),
		"{text:?}"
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

#[test]
fn run_log_holds_placeholder() {
	let record = script::at(None, Event::Info(vec![secret("pw-fake")]));
	let mut console = append(true, Sink::Stdout);
	let mut file = append(false, Sink::RunLog);
	assert_eq!(
		run(&mut console, slice::from_ref(&record)),
		[(Sink::Stdout, "info: pw-fake\n".to_owned())]
	);
	assert_eq!(
		run(&mut file, &[record]),
		[(Sink::RunLog, "info: <hidden>\n".to_owned())]
	);
}

#[test]
fn run_log_hides_secret_inside_prose() {
	let record = script::at(
		None,
		Event::Error(Notice {
			prose: prose!("login {}", secret("pw-fake")),
			help: None,
		}),
	);
	let frame = run(&mut append(false, Sink::RunLog), &[record]);
	assert_eq!(
		frame,
		[(Sink::RunLog, "error: login <hidden>\n".to_owned())]
	);
}

#[test]
fn secret_reaches_run_log_and_task_log_redacted() {
	let notice = script::at(
		None,
		Event::Warn(prose!("login {}", secret("pw-fake")).into()),
	);
	let record_list = [
		script::started(1, "build"),
		notice,
		script::output(1, "compiling"),
	];
	let mut terminal = append(true, Sink::Stdout);
	let mut run_log = append(false, Sink::RunLog);
	let mut task_log_append = append(false, Sink::TaskLog(TaskId(1)));
	let mut task_log = Solo::new(TaskLog);
	assert_eq!(
		run(&mut terminal, &record_list),
		[(Sink::Stderr, "warning: login pw-fake\n".to_owned())]
	);
	assert_eq!(
		run(&mut run_log, &record_list),
		[(Sink::RunLog, "warning: login <hidden>\n".to_owned())]
	);
	assert_eq!(
		run(&mut task_log_append, &record_list),
		[(
			Sink::TaskLog(TaskId(1)),
			"warning: login <hidden>\n".to_owned()
		)]
	);
	let task_log_text: String = record_list
		.iter()
		.flat_map(|record| task_log.apply(record).0)
		.map(|(_, text)| text)
		.collect();
	assert_eq!(task_log_text, "compiling\n");
}

#[test]
fn append_has_no_live_region() {
	let mut append = append(true, Sink::Stdout);
	assert_eq!(append.abandon(), Frame::default());
	assert_eq!(append.erase_live(), Frame::default());
	assert_eq!(append.hold_live(), Frame::default());
	assert_eq!(append.redraw_live(), Frame::default());
	assert_eq!(append.release_live(), Frame::default());
	assert_eq!(append.resize(None), Frame::default());
}

#[test]
fn append_debug_names_its_sink_without_the_serializer() {
	let append = log_append(Box::new(Plain::new(&THEME)), false, Sink::RunLog);
	assert_eq!(
		format!("{append:?}"),
		"Append { diagnostic_shape: Log, shape: Log, show_debug: false, split_stderr: false, target: RunLog, .. }"
	);
}
