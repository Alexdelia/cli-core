use std::time::Duration;

use super::{LineShape, task_finished, task_head, task_running};
use crate::event::TaskOutcome;
use crate::glyph::GlyphMode;
use crate::resource::{Command, Label};
use crate::test_support::shown::{ansi_line, markup_line, plain_line};
use crate::{Tone, label};

fn command(argv: &[&str]) -> Command {
	Command::from(argv)
}

#[test]
fn terminal_head_is_the_pending_run_line() {
	let command = command(&["cargo", "build"]);
	let line = task_head(&label!("build"), Some(&command), LineShape::Terminal);
	assert_eq!(line.tone, Tone::Pending);
	assert_eq!(plain_line(&line), "RUN  build cargo build");
	assert_eq!(
		ansi_line(GlyphMode::Ascii, &line),
		"\x1b[36m\x1b[2m\x1b[3mRUN\x1b[0m  \x1b[35m\x1b[2m\x1b[3mbuild\x1b[0m \x1b[2m\x1b[3mcargo build\x1b[0m"
	);
}

#[test]
fn running_line_ends_with_the_pending_elapsed_in_whole_second() {
	let command = command(&["cargo", "build"]);
	let line = task_running(
		&label!("build"),
		Some(&command),
		Duration::from_millis(1250),
	);
	assert_eq!(line.tone, Tone::Pending);
	assert_eq!(plain_line(&line), "RUN  build cargo build\t1s");
	let colored = ansi_line(GlyphMode::Ascii, &line);
	assert!(
		colored.ends_with("\t\x1b[34m\x1b[2m\x1b[3m1s\x1b[0m"),
		"{colored:?}"
	);
}

#[test]
fn running_line_under_a_second_shows_zero_second() {
	let line = task_running(&label!("build"), None, Duration::from_millis(999));
	assert_eq!(plain_line(&line), "RUN  build\t0s");
}

#[test]
fn terminal_head_leaves_out_a_label_naming_the_program() {
	let command = command(&["sh", "-c", "x"]);
	let line = task_head(&label!("sh"), Some(&command), LineShape::Terminal);
	assert_eq!(plain_line(&line), "RUN  sh -c x");
}

#[test]
fn log_head_is_the_label_and_a_dollar_before_the_command() {
	let cargo_build = command(&["cargo", "build"]);
	let line = task_head(&label!("build"), Some(&cargo_build), LineShape::Log);
	assert_eq!(line.tone, Tone::Normal);
	assert_eq!(plain_line(&line), "build $ cargo build");
	assert_eq!(
		markup_line(&line),
		"{label}build{/} {separator}${/} {command}cargo build{/}"
	);
	let program = command(&["sh", "-c", "x"]);
	assert_eq!(
		plain_line(&task_head(&label!("sh"), Some(&program), LineShape::Log)),
		"sh $ sh -c x"
	);
	assert_eq!(
		plain_line(&task_head(&label!("build"), None, LineShape::Log)),
		"build $"
	);
}

#[test]
fn task_failed_terminal() {
	let line = task_finished(
		TaskOutcome::Failed,
		&label!("build"),
		None,
		1250,
		LineShape::Terminal,
	);
	assert_eq!(plain_line(&line), "KO   build\t1s 250ms");
}

#[test]
fn task_line_log_has_no_padding_and_no_tab() {
	let command = command(&["cargo", "build"]);
	let passed = task_finished(
		TaskOutcome::Passed,
		&label!("build"),
		Some(&command),
		340,
		LineShape::Log,
	);
	assert_eq!(plain_line(&passed), "OK build cargo build 340ms");
	let failed = task_finished(
		TaskOutcome::Failed,
		&label!("build"),
		Some(&command),
		1250,
		LineShape::Log,
	);
	assert_eq!(plain_line(&failed), "KO build cargo build 1s 250ms");
}

#[test]
fn exec_label_rule_on_the_task_line() {
	let command = command(&["sh", "-c", "x"]);
	let line = |label: Label| {
		plain_line(&task_finished(
			TaskOutcome::Passed,
			&label,
			Some(&command),
			2,
			LineShape::Log,
		))
	};
	assert_eq!(line(label!("sh")), "OK sh -c x 2ms");
	assert_eq!(line(label!("escape")), "OK escape sh -c x 2ms");
}

#[test]
fn terminal_task_line_keeps_its_column() {
	let passed = task_finished(
		TaskOutcome::Passed,
		&label!("build"),
		None,
		340,
		LineShape::Terminal,
	);
	assert_eq!(plain_line(&passed), "OK   build\t340ms");
	let command = command(&["x"]);
	let skipped = task_finished(
		TaskOutcome::Skipped,
		&label!("build"),
		Some(&command),
		0,
		LineShape::Terminal,
	);
	assert_eq!(plain_line(&skipped), "SKIP build x\t0ms");
}
