use std::path::Path;

use super::{Append, Sink};
use crate::core_theme::THEME;
use crate::event::{Event, Notice, Record, TaskId, TaskOutcome};
use crate::layout::LineShape;
use crate::prose;
use crate::resource::diagnostic::{self, diagnostic};
use crate::serializer::Plain;
use crate::test_support::script;
use crate::test_support::solo::Solo;

const LOG: &str = "/run/ruff-check.log";

fn applied(record_list: &[Record]) -> Vec<String> {
	let append = Append::new(
		Box::new(Plain::new(&THEME)),
		true,
		Sink::Stdout,
		LineShape::Log,
	);
	let mut solo = Solo::new(append);
	record_list
		.iter()
		.flat_map(|record| solo.apply(record).0)
		.map(|(sink, text)| {
			let name = if sink == Sink::Stderr { "err" } else { "out" };
			format!("{name} {}", text.trim_end())
		})
		.collect()
}

fn failing(count: u32, path: &str) -> Vec<Record> {
	(1..=count)
		.map(|line| script::failing_diagnostic(1, path, line, "bad"))
		.collect()
}

fn untouched(count: u32, path: &str) -> Vec<Record> {
	(1..=count)
		.map(|line| script::untouched_diagnostic(1, path, line, "bad"))
		.collect()
}

fn check(body: Vec<Vec<Record>>, outcome: TaskOutcome) -> Vec<String> {
	let mut record_list = vec![script::started(1, "python-lint")];
	record_list.extend(body.into_iter().flatten());
	record_list.push(script::finished(1, outcome, 7));
	applied(&record_list)
}

fn log_info() -> Vec<Record> {
	vec![script::info_on(1, Path::new(LOG))]
}

#[test]
fn failed_check_final_block_lists_diagnostics_capped_at_20() {
	let line_list = check(
		vec![failing(25, "a.py"), untouched(3, "b.py"), log_info()],
		TaskOutcome::Failed,
	);
	insta::with_settings!({ prepend_module_to_snapshot => false }, {
		insta::assert_snapshot!(
			"failed_check_final_block_lists_diagnostics_capped_at_20",
			line_list.join("\n")
		);
	});
}

#[test]
fn untouched_diagnostic_fills_the_room_the_failing_leave_under_a_header() {
	let line_list = check(
		vec![failing(2, "a.py"), untouched(2, "b.py"), log_info()],
		TaskOutcome::Failed,
	);
	assert_eq!(
		line_list,
		[
			"out python-lint $",
			"err error: a.py:1: bad",
			"err error: a.py:2: bad",
			"err warning: not touched by this branch",
			"err warning: b.py:1: bad",
			"err warning: b.py:2: bad",
			"out info: /run/ruff-check.log",
			"out KO python-lint 7ms",
		]
	);
}

#[test]
fn untouched_diagnostic_cut_by_the_cap_is_counted() {
	let line_list = check(
		vec![failing(19, "a.py"), untouched(3, "b.py"), log_info()],
		TaskOutcome::Failed,
	);
	assert_eq!(
		line_list[20..],
		[
			"err warning: not touched by this branch",
			"err warning: b.py:1: bad",
			"err warning: +2 more",
			"out info: /run/ruff-check.log",
			"out KO python-lint 7ms",
		]
	);
}

#[test]
fn passed_check_shows_untouched_diagnostic_without_head_or_pointer() {
	let line_list = check(vec![untouched(1, "b.py")], TaskOutcome::Passed);
	assert_eq!(
		line_list,
		[
			"err warning: not touched by this branch",
			"err warning: b.py:1: bad",
			"out OK python-lint 7ms",
		]
	);
}

#[test]
fn failed_check_without_log_has_no_pointer() {
	let line_list = check(vec![failing(1, "a.py")], TaskOutcome::Failed);
	assert_eq!(
		line_list,
		[
			"out python-lint $",
			"err error: a.py:1: bad",
			"out KO python-lint 7ms",
		]
	);
}

#[test]
fn held_diagnostic_prints_nothing_until_the_task_finishes() {
	let started = applied(&[script::started(1, "python-lint")]);
	assert_eq!(started, Vec::<String>::new());
	let held = applied(&[
		script::started(1, "python-lint"),
		script::failing_diagnostic(1, "a.py", 1, "bad"),
		script::untouched_diagnostic(1, "b.py", 1, "bad"),
		script::info_on(1, Path::new(LOG)),
	]);
	assert_eq!(held, Vec::<String>::new());
}

#[test]
fn diagnostic_of_a_task_that_is_not_running_prints_at_once() {
	let line_list = applied(&[
		script::failing_diagnostic(1, "a.py", 1, "bad"),
		script::started(1, "python-lint"),
		script::finished(1, TaskOutcome::Passed, 7),
		script::untouched_diagnostic(1, "b.py", 2, "late"),
	]);
	assert_eq!(
		line_list,
		[
			"err error: a.py:1: bad",
			"out OK python-lint 7ms",
			"err warning: b.py:2: late",
		]
	);
}

#[test]
fn notice_without_a_diagnostic_and_info_without_one_print_at_once() {
	let record_list = [
		script::started(1, "build"),
		Record {
			task: Some(TaskId(1)),
			..script::error("boom")
		},
		script::info_on(1, Path::new(LOG)),
	];
	assert_eq!(
		applied(&record_list),
		["err error: boom", "out info: /run/ruff-check.log"]
	);
}

#[test]
fn diagnostic_standing_follows_the_flag_not_the_event_kind() {
	let failing_warn = script::at(
		Some(1),
		Event::Warn(Notice::from(prose!(
			"{}",
			diagnostic(Some("a.py"), Some(1), "bad")
		))),
	);
	let untouched_error = script::at(
		Some(1),
		Event::Error(Notice::from(prose!(
			"{}",
			diagnostic::untouched(Some("b.py"), Some(2), "old")
		))),
	);
	let line_list = check(
		vec![vec![failing_warn, untouched_error]],
		TaskOutcome::Failed,
	);
	assert_eq!(
		line_list,
		[
			"out python-lint $",
			"err error: a.py:1: bad",
			"err warning: not touched by this branch",
			"err warning: b.py:2: old",
			"out KO python-lint 7ms",
		]
	);
}
