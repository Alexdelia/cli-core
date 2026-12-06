use super::{LineShape, run_line};
use crate::event::{RunScope, TaskOutcome};
use crate::label;
use crate::run_dir::RunSummary;
use crate::test_support::shown::{markup_line, plain_line};

const NAME: &str = "2026-12-31T23:59:59+02:00_doctor_4242";

fn summary(scoped: bool, outcome: Option<TaskOutcome>) -> RunSummary {
	RunSummary {
		duration_ms: outcome.map(|_| 1250),
		name: NAME.to_owned(),
		outcome,
		process: label!("doctor"),
		scope: scoped.then(|| RunScope {
			label: "demo-1".to_owned(),
			path: "/home/demo/dev/demo-1".to_owned(),
		}),
	}
}

fn line(scoped: bool, outcome: Option<TaskOutcome>, shape: LineShape) -> String {
	plain_line(&run_line(&summary(scoped, outcome), shape))
}

#[test]
fn run_line_terminal() {
	assert_eq!(
		line(true, Some(TaskOutcome::Passed), LineShape::Terminal),
		format!("OK   {NAME}\tdemo-1\t1s 250ms")
	);
}

#[test]
fn run_line_log() {
	assert_eq!(
		line(true, Some(TaskOutcome::Passed), LineShape::Log),
		format!("OK {NAME} demo-1 1s 250ms")
	);
}

#[test]
fn run_line_failed_outside_a_scope() {
	assert_eq!(
		line(false, Some(TaskOutcome::Failed), LineShape::Terminal),
		format!("KO   {NAME}\t1s 250ms")
	);
	assert_eq!(
		line(false, Some(TaskOutcome::Failed), LineShape::Log),
		format!("KO {NAME} 1s 250ms")
	);
}

#[test]
fn run_line_in_progress_has_the_run_word_and_no_duration() {
	assert_eq!(
		line(true, None, LineShape::Terminal),
		format!("RUN  {NAME}\tdemo-1")
	);
	assert_eq!(
		line(true, None, LineShape::Log),
		format!("RUN {NAME} demo-1")
	);
}

#[test]
fn run_line_scope_is_its_label_not_a_git_branch() {
	assert_eq!(
		markup_line(&run_line(&summary(true, None), LineShape::Log)),
		format!("{{outcome}}RUN{{/}} {{path.file}}{NAME}{{/}} {{scope.label}}demo-1{{/}}")
	);
}
