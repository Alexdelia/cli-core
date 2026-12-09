use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use app::test_support::demo_app::DEMO;
use app::test_support::sandbox::{Sandbox, UID};
use app::{AppId, Environment};
use clap_complete::engine::{ArgValueCandidates, CompletionCandidate};
use log_filter::LogFilter;
use ui::UiEnv;

use crate::run_candidate::{
	EnvironmentSource, run_candidate_from, run_name_candidate_list, run_or_process_candidate_from,
	run_or_process_candidate_list,
};
use crate::{run_candidate, run_or_process_candidate};

const OLDEST: &str = "2026-12-31T21:00:00+02:00_exec_1";
const MIDDLE: &str = "2026-12-31T22:00:00+02:00_hello-world_2";
const NEWEST: &str = "2026-12-31T23:59:59+02:00_exec_4242";

fn value_list(candidate_list: &[CompletionCandidate]) -> Vec<String> {
	candidate_list
		.iter()
		.map(|candidate| candidate.get_value().to_string_lossy().into_owned())
		.collect()
}

fn recorded_root(root: &Path) -> &Path {
	for name in [MIDDLE, NEWEST, OLDEST] {
		fs::create_dir_all(root.join(name)).unwrap();
	}
	root
}

fn sandboxed(tmpdir: PathBuf) -> EnvironmentSource {
	Box::new(move |app| Environment {
		app,
		config_home: None,
		cwd: Ok(tmpdir.clone()),
		home: None,
		log_filter: LogFilter::default(),
		path: OsString::new(),
		tmpdir: Some(tmpdir.clone()),
		ui: UiEnv::default(),
		uid: UID,
	})
}

fn recorded_sandbox() -> Sandbox {
	let sandbox = Sandbox::new().unwrap();
	let _root = recorded_root(&sandbox.log_root());
	sandbox
}

#[test]
fn run_completion_lists_newest_first() {
	let tmp = tempfile::tempdir().unwrap();
	let root = recorded_root(tmp.path());
	symlink(root.join(NEWEST), root.join("latest")).unwrap();
	fs::write(root.join("notes.txt"), "").unwrap();
	assert_eq!(
		value_list(&run_name_candidate_list(root)),
		[NEWEST, MIDDLE, OLDEST]
	);
}

#[test]
fn run_completion_adds_process_name() {
	let tmp = tempfile::tempdir().unwrap();
	let root = recorded_root(tmp.path());
	assert_eq!(
		value_list(&run_or_process_candidate_list(root)),
		[NEWEST, MIDDLE, OLDEST, "exec", "hello-world"]
	);
	assert_eq!(
		value_list(&run_or_process_candidate_list(&root.join("missing"))),
		Vec::<String>::new()
	);
}

#[test]
fn run_completion_without_root_is_empty_and_creates_nothing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = tmp.path().join("demo-1000").join("log");
	assert_eq!(
		value_list(&run_name_candidate_list(&root)),
		Vec::<String>::new()
	);
	assert!(!tmp.path().join("demo-1000").exists());
}

#[test]
fn run_candidate_lists_recorded_runs() {
	let sandbox = recorded_sandbox();
	let candidate = run_candidate_from(DEMO, sandboxed(sandbox.dir.path().to_path_buf()));
	assert_eq!(
		value_list(&candidate.candidates()),
		[NEWEST, MIDDLE, OLDEST]
	);
}

#[test]
fn run_or_process_candidate_adds_the_process_names() {
	let sandbox = recorded_sandbox();
	let candidate =
		run_or_process_candidate_from(DEMO, sandboxed(sandbox.dir.path().to_path_buf()));
	assert_eq!(
		value_list(&candidate.candidates()),
		[NEWEST, MIDDLE, OLDEST, "exec", "hello-world"]
	);
}

#[test]
fn run_candidate_reads_the_log_of_its_own_app() {
	let sandbox = recorded_sandbox();
	let other = AppId {
		name: "other",
		..DEMO
	};
	let candidate =
		run_or_process_candidate_from(other, sandboxed(sandbox.dir.path().to_path_buf()));
	assert_eq!(value_list(&candidate.candidates()), Vec::<String>::new());
}

#[test]
fn public_candidates_only_build() {
	let type_name = format!("{:?}", ArgValueCandidates::new(Vec::new));
	assert_eq!(format!("{:?}", run_candidate(DEMO)), type_name);
	assert_eq!(format!("{:?}", run_or_process_candidate(DEMO)), type_name);
}
