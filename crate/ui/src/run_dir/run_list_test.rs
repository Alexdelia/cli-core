use std::fs::{self, File};
use std::path::Path;

use rustix::fs::{FlockOperation, flock};

use super::create::create;
use super::run_filter::RunFilter;
use super::run_id::RunId;
use super::run_list::run_list;
use super::run_summary::RunSummary;
use super::scope_filter::ScopeFilter;
use crate::event::{RunScope, TaskOutcome};
use crate::label;
use crate::resource::Label;
use crate::test_support::event_text::event_text;
use crate::test_support::private_root::private_root;
use crate::test_support::script;
use crate::test_support::zone::zoned_at;

const SCHEMA_TWO_HEADER: &str = r#"{"seq":0,"at":"1970-01-01T00:00:00Z","task":null,"event":{"run_started":{"schema":2,"process":"doctor","argv":[],"cwd":"/","pid":1,"version":"0","size":null}}}"#;

fn scope(label: &str) -> RunScope {
	RunScope {
		label: label.to_owned(),
		path: format!("/home/demo/dev/{label}"),
	}
}

fn write_run(
	root: &Path,
	second: i8,
	process: Label,
	scope: Option<RunScope>,
	summary: Option<(TaskOutcome, u64)>,
) -> String {
	let id = RunId::new(zoned_at(23, second), process, 1);
	let name = id.to_string();
	let (_, dir) = create(root, id).unwrap();
	let mut record_list = vec![script::run_started_in(scope)];
	record_list.extend(script::output_list(0, 1, 0, 3));
	record_list.extend(summary.map(|(outcome, ms)| script::summary(outcome, 1, 1, ms)));
	fs::write(dir.join("events.jsonl"), event_text(&record_list)).unwrap();
	name
}

const fn any(process: Option<Label>) -> RunFilter {
	RunFilter {
		process,
		scope: ScopeFilter::Any,
	}
}

#[test]
fn run_list_is_newest_first_and_limited() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let name_list: Vec<String> = (1..=4)
		.map(|second| {
			write_run(
				&root,
				second,
				label!("doctor"),
				None,
				Some((TaskOutcome::Passed, 10)),
			)
		})
		.collect();
	let listed: Vec<String> = run_list(&root, &any(None), 3)
		.unwrap()
		.into_iter()
		.map(|summary| summary.name)
		.collect();
	assert_eq!(listed, [3, 2, 1].map(|index| name_list[index].clone()));
	assert_eq!(
		run_list(&root, &any(None), 0).unwrap(),
		Vec::<RunSummary>::new()
	);
}

#[test]
fn run_list_carries_outcome_duration_process_and_scope() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _other_1 = write_run(
		&root,
		1,
		label!("exec"),
		Some(scope("demo-1")),
		Some((TaskOutcome::Failed, 1250)),
	);
	let list = run_list(&root, &any(None), 5).unwrap();
	assert_eq!(list.len(), 1);
	assert_eq!(list[0].process, label!("exec"));
	assert_eq!(list[0].scope, Some(scope("demo-1")));
	assert_eq!(list[0].outcome, Some(TaskOutcome::Failed));
	assert_eq!(list[0].duration_ms, Some(1250));
}

#[test]
fn in_progress_run_has_no_outcome() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let name = write_run(&root, 1, label!("doctor"), None, None);
	let lock = File::create(root.join(name).join("run.lock")).unwrap();
	flock(&lock, FlockOperation::NonBlockingLockExclusive).unwrap();
	let list = run_list(&root, &any(None), 5).unwrap();
	assert_eq!((list[0].outcome, list[0].duration_ms), (None, None));
}

#[test]
fn run_whose_writer_is_gone_without_a_summary_failed() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let name = write_run(&root, 1, label!("doctor"), None, None);
	fs::write(root.join(&name).join("run.lock"), "").unwrap();
	let _other_2 = write_run(&root, 2, label!("doctor"), None, None);
	let list = run_list(&root, &any(None), 5).unwrap();
	let outcome_list: Vec<_> = list
		.iter()
		.map(|summary| (summary.outcome, summary.duration_ms))
		.collect();
	assert_eq!(outcome_list, [(Some(TaskOutcome::Failed), None); 2]);
}

#[test]
fn run_list_honors_process_and_scope_and_skips_each_headerless_run() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _other_3 = write_run(&root, 1, label!("doctor"), Some(scope("demo-1")), None);
	let _other_4 = write_run(&root, 2, label!("exec"), Some(scope("demo-1")), None);
	let _other_5 = write_run(&root, 3, label!("doctor"), Some(scope("demo-2")), None);
	let _other_6 = write_run(&root, 4, label!("doctor"), None, None);
	let broken = write_run(&root, 5, label!("doctor"), None, None);
	fs::write(root.join(&broken).join("events.jsonl"), "{\n").unwrap();
	let name_list_of = |filter: &RunFilter| -> Vec<(String, Label)> {
		run_list(&root, filter, 10)
			.unwrap()
			.into_iter()
			.map(|summary| (summary.name, summary.process))
			.collect()
	};
	let inside = RunFilter {
		process: Some(label!("doctor")),
		scope: ScopeFilter::Inside("/home/demo/dev/demo-1".to_owned()),
	};
	assert_eq!(name_list_of(&inside).len(), 1);
	let outside = RunFilter {
		process: None,
		scope: ScopeFilter::Outside,
	};
	assert_eq!(name_list_of(&outside).len(), 1);
	assert_eq!(name_list_of(&any(None)).len(), 4);
	assert_eq!(name_list_of(&any(Some(label!("exec")))).len(), 1);
}

#[test]
fn schema_two_run_is_skipped_by_run_list() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let current = write_run(&root, 1, label!("doctor"), None, None);
	let old = write_run(&root, 2, label!("doctor"), None, None);
	fs::write(
		root.join(old).join("events.jsonl"),
		format!("{SCHEMA_TWO_HEADER}\n"),
	)
	.unwrap();
	let listed: Vec<String> = run_list(&root, &any(None), 10)
		.unwrap()
		.into_iter()
		.map(|summary| summary.name)
		.collect();
	assert_eq!(listed, [current]);
	let outside = RunFilter {
		process: None,
		scope: ScopeFilter::Outside,
	};
	assert_eq!(run_list(&root, &outside, 10).unwrap().len(), 1);
}

#[test]
fn run_list_of_a_missing_root_is_an_error() {
	let missing = tempfile::tempdir().unwrap().path().join("missing");
	let _refused = run_list(&missing, &any(None), 5).unwrap_err();
}
