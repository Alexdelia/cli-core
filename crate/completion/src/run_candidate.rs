use std::path::Path;

use app::{AppId, Environment};
use clap_complete::engine::{ArgValueCandidates, CompletionCandidate};
use ui::run_dir::{log_root, run_id_list, run_name_list};

pub(crate) type EnvironmentSource = Box<dyn Fn(AppId) -> Environment + Send + Sync>;
type CandidateList = fn(&Path) -> Vec<CompletionCandidate>;

#[must_use]
pub fn run_candidate(app: AppId) -> ArgValueCandidates {
	run_candidate_from(app, Box::new(Environment::from_process))
}

#[must_use]
pub fn run_or_process_candidate(app: AppId) -> ArgValueCandidates {
	run_or_process_candidate_from(app, Box::new(Environment::from_process))
}

pub(crate) fn run_candidate_from(app: AppId, source: EnvironmentSource) -> ArgValueCandidates {
	candidate_under(app, source, run_name_candidate_list)
}

pub(crate) fn run_or_process_candidate_from(
	app: AppId,
	source: EnvironmentSource,
) -> ArgValueCandidates {
	candidate_under(app, source, run_or_process_candidate_list)
}

fn candidate_under(
	app: AppId,
	source: EnvironmentSource,
	list: CandidateList,
) -> ArgValueCandidates {
	ArgValueCandidates::new(move || {
		let env = source(app);
		list(&log_root(app.name, env.tmpdir.as_deref(), env.uid))
	})
}

pub(crate) fn run_name_candidate_list(root: &Path) -> Vec<CompletionCandidate> {
	run_name_list(root)
		.unwrap_or_default()
		.into_iter()
		.map(CompletionCandidate::new)
		.collect()
}

pub(crate) fn run_or_process_candidate_list(root: &Path) -> Vec<CompletionCandidate> {
	let run_list = run_id_list(root).unwrap_or_default();
	let mut process_list: Vec<&str> = Vec::new();
	for id in &run_list {
		let process = id.process().as_str();
		if !process_list.contains(&process) {
			process_list.push(process);
		}
	}
	run_list
		.iter()
		.map(ToString::to_string)
		.chain(process_list.into_iter().map(str::to_owned))
		.map(CompletionCandidate::new)
		.collect()
}
