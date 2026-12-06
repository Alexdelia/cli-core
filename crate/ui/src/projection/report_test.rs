use super::{Append, Frame, Report, Sink};
use crate::core_theme::THEME;
use crate::event::{Record, TaskOutcome};
use crate::layout::LineShape;
use crate::serializer::Plain;
use crate::test_support::script;
use crate::test_support::solo::Solo;

fn plain_append(split_stderr: bool) -> Append {
	Append::new(
		Box::new(Plain::new(&THEME)),
		split_stderr,
		Sink::Stdout,
		LineShape::Log,
	)
}

fn report(split_stderr: bool) -> Solo<Report> {
	Solo::new(Report::over(plain_append(split_stderr)))
}

#[test]
fn report_ignores_tick_and_debug() {
	let mut report = report(true);
	report.feed(&[script::started(1, "build")]);
	assert_eq!(report.apply(&script::tick(1)), Frame::default());
	assert_eq!(report.apply(&script::debug()), Frame::default());
}

fn run(report: &mut Solo<Report>, record_list: &[Record]) -> Vec<(Sink, String)> {
	record_list
		.iter()
		.flat_map(|record| report.apply(record).0)
		.collect()
}

fn owned(frame: &[(Sink, &str)]) -> Vec<(Sink, String)> {
	frame
		.iter()
		.map(|&(sink, text)| (sink, text.to_owned()))
		.collect()
}

#[test]
fn report_final_state_only() {
	let tmp = tempfile::tempdir().unwrap();
	let name_list: Vec<String> = (1_u32..=12).map(|index| format!("line {index}")).collect();
	let line_list: Vec<&str> = name_list.iter().map(String::as_str).collect();
	let mut record_list = vec![
		script::run_started(Some((6, 80))),
		script::info(),
		script::started(1, "build"),
		script::output(1, "compiling"),
		script::finished(1, TaskOutcome::Passed, 340),
		script::started(2, "lint"),
		script::output(2, "checked"),
		script::finished(2, TaskOutcome::Passed, 20),
		script::started(3, "test"),
	];
	record_list.extend(line_list.iter().map(|text| script::output(3, text)));
	record_list.push(script::finished(3, TaskOutcome::Failed, 1250));
	record_list.push(script::summary(TaskOutcome::Failed, 2, 3, 1610));
	let mut report = Solo::in_dir(Report::over(plain_append(true)), tmp.path());
	let log = format!("{}/test.log", tmp.path().display());
	let prefixed: Vec<String> = line_list
		.iter()
		.map(|line| format!("test | {line}"))
		.collect();
	let pointer = format!("test = {log}");
	let mut expected_text = vec!["OK build 340ms", "OK lint 20ms", "test $"];
	expected_text.extend(prefixed.iter().map(String::as_str));
	expected_text.extend([pointer.as_str(), "KO test 1s 250ms", "KO 2|1/3 1s 610ms"]);
	let expected: Vec<(Sink, String)> = expected_text
		.into_iter()
		.map(|text| (Sink::Stdout, format!("{text}\n")))
		.collect();
	assert_eq!(run(&mut report, &record_list), expected);
}

#[test]
fn report_keeps_error_and_warn_on_their_stream() {
	let record_list = [script::warn("careful"), script::error("broken")];
	assert_eq!(
		run(&mut report(true), &record_list),
		owned(&[
			(Sink::Stderr, "warning: careful\n"),
			(Sink::Stderr, "error: broken\n"),
		])
	);
	assert_eq!(
		run(&mut report(false), &record_list),
		owned(&[
			(Sink::Stdout, "warning: careful\n"),
			(Sink::Stdout, "error: broken\n"),
		])
	);
}
