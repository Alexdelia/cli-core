use super::Sink;
use crate::core_theme::THEME;
use crate::event::{Record, TaskOutcome};
use crate::serializer::Plain;
use crate::test_support::append_run::{append, log_append, run, text_list};
use crate::test_support::script;
use crate::test_support::solo::Solo;
use std::slice;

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
