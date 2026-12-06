use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::create::create;
use super::resolve_error::ResolveError;
use super::run_filter::RunFilter;
use super::run_id::RunId;
use super::scope_filter::ScopeFilter;
use super::select::select;
use crate::event::{RunScope, encode};
use crate::label;
use crate::resource::Label;
use crate::test_support::private_root::private_root;
use crate::test_support::scope_name::WORKTREE;
use crate::test_support::script;
use crate::test_support::zone::zoned_at;

const DEMO_1: &str = "/home/demo/dev/demo-1";
const DEMO_2: &str = "/home/demo/dev/demo-2";

const SCHEMA_TWO_HEADER: &str = r#"{"seq":0,"at":"1970-01-01T00:00:00Z","task":null,"event":{"run_started":{"schema":2,"process":"doctor","argv":[],"cwd":"/","pid":1,"version":"0","size":null,"worktree":{"path":"/home/demo/dev/demo-1","branch":"demo-1"}}}}"#;

fn scope(path: &str) -> RunScope {
	RunScope {
		label: path.rsplit('/').next().unwrap().to_owned(),
		path: path.to_owned(),
	}
}

fn empty_run(root: &Path, second: i8, process: Label) -> PathBuf {
	create(root, RunId::new(zoned_at(23, second), process, 1))
		.unwrap()
		.1
}

fn recorded(root: &Path, second: i8, process: Label, path: Option<&str>) -> PathBuf {
	let run = empty_run(root, second, process);
	let header = script::run_started_in(path.map(scope));
	fs::write(run.join("events.jsonl"), format!("{}\n", encode(&header))).unwrap();
	run
}

const fn of(process: Label, scope: ScopeFilter) -> RunFilter {
	RunFilter {
		process: Some(process),
		scope,
	}
}

fn inside(path: &str) -> ScopeFilter {
	ScopeFilter::Inside(path.to_owned())
}

fn doctor_in(root: &Path, scope: ScopeFilter) -> Result<PathBuf, ResolveError> {
	select(root, &of(label!("doctor"), scope), WORKTREE)
}

#[test]
fn select_by_process_in_scope() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let in_first = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let in_second = recorded(&root, 2, label!("doctor"), Some(DEMO_2));
	let outside = recorded(&root, 3, label!("doctor"), None);
	let _other_1 = recorded(&root, 4, label!("exec"), Some(DEMO_1));
	let _other_2 = recorded(&root, 5, label!("exec"), None);
	assert_eq!(doctor_in(&root, inside(DEMO_1)), Ok(in_first));
	assert_eq!(doctor_in(&root, inside(DEMO_2)), Ok(in_second));
	assert_eq!(doctor_in(&root, ScopeFilter::Outside), Ok(outside.clone()));
	assert_eq!(doctor_in(&root, ScopeFilter::Any), Ok(outside));
}

#[test]
fn select_outside_skips_each_scoped_run() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let outside = recorded(&root, 1, label!("doctor"), None);
	let _other_3 = recorded(&root, 2, label!("doctor"), Some(DEMO_1));
	assert_eq!(doctor_in(&root, ScopeFilter::Outside), Ok(outside));
}

#[test]
fn select_without_process_takes_the_newest_run_of_the_scope() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _other_4 = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let exec = recorded(&root, 2, label!("exec"), Some(DEMO_1));
	let _other_5 = recorded(&root, 3, label!("exec"), Some(DEMO_2));
	let filter = RunFilter {
		process: None,
		scope: inside(DEMO_1),
	};
	assert_eq!(select(&root, &filter, WORKTREE), Ok(exec));
}

#[test]
fn select_without_match_names_the_process() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _other_6 = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let error = select(&root, &of(label!("exec"), ScopeFilter::Any), WORKTREE).unwrap_err();
	assert_eq!(
		error.to_string(),
		format!("no run of exec under {}", root.display())
	);
	assert_eq!(
		error,
		ResolveError::NoMatch {
			process: Some(label!("exec")),
			root,
			scope: ScopeFilter::Any,
			scope_name: WORKTREE,
		}
	);
}

#[test]
fn select_without_match_carries_the_scope() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _other_7 = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	assert_eq!(
		doctor_in(&root, inside(DEMO_2)),
		Err(ResolveError::NoMatch {
			process: Some(label!("doctor")),
			root,
			scope: inside(DEMO_2),
			scope_name: WORKTREE,
		})
	);
}

#[test]
fn select_skips_an_empty_or_truncated_header() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let inside_match = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let outside_match = recorded(&root, 2, label!("doctor"), None);
	let empty = empty_run(&root, 3, label!("doctor"));
	fs::write(empty.join("events.jsonl"), "").unwrap();
	let truncated = empty_run(&root, 4, label!("doctor"));
	fs::write(truncated.join("events.jsonl"), r#"{"seq":0,"#).unwrap();
	assert_eq!(doctor_in(&root, inside(DEMO_1)), Ok(inside_match));
	assert_eq!(doctor_in(&root, ScopeFilter::Outside), Ok(outside_match));
}

#[test]
fn select_inside_a_scope_skips_a_schema_two_run() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let current = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let old = empty_run(&root, 2, label!("doctor"));
	fs::write(old.join("events.jsonl"), format!("{SCHEMA_TWO_HEADER}\n")).unwrap();
	assert_eq!(doctor_in(&root, inside(DEMO_1)), Ok(current));
	assert_eq!(doctor_in(&root, ScopeFilter::Any), Ok(old));
}

#[test]
fn select_skips_a_newer_run_without_header_and_reads_only_the_first_line() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let matched = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let mut text = fs::read_to_string(matched.join("events.jsonl")).unwrap();
	text.push_str("{\n");
	fs::write(matched.join("events.jsonl"), text).unwrap();
	let _other_8 = empty_run(&root, 2, label!("doctor"));
	assert_eq!(doctor_in(&root, inside(DEMO_1)), Ok(matched));
}

#[test]
fn select_any_scope_reads_no_header() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let _other_9 = recorded(&root, 1, label!("doctor"), Some(DEMO_1));
	let newest = empty_run(&root, 2, label!("doctor"));
	assert_eq!(doctor_in(&root, ScopeFilter::Any), Ok(newest));
}

#[test]
fn select_of_a_missing_root_is_no_run() {
	let missing = tempfile::tempdir().unwrap().path().join("missing");
	assert_eq!(
		doctor_in(&missing, ScopeFilter::Any),
		Err(ResolveError::NoRun { root: missing })
	);
}

#[test]
fn select_of_an_unreadable_root_is_io_error() {
	let tmp = tempfile::tempdir().unwrap();
	let blocker = tmp.path().join("blocker");
	fs::write(&blocker, "").unwrap();
	assert_eq!(
		doctor_in(&blocker, ScopeFilter::Any),
		Err(ResolveError::Io {
			kind: io::ErrorKind::NotADirectory,
			root: blocker.clone(),
		})
	);
}
