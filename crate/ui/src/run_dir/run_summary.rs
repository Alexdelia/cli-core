use std::fs::File;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::liveness::is_live;
use super::run_id::RunId;
use crate::backward_read::{LogSource, backward_find};
use crate::event::{Event, RunHeader, RunScope, TaskOutcome, decode};
use crate::resource::Label;
use crate::run_file_name::EVENT_FILE_NAME;

const SUMMARY_BLOCK_SIZE: usize = 4 * 1024;
pub(super) const SUMMARY_BYTE_LIMIT: u64 = 16 * 1024;
const WRITER_GONE: (Option<TaskOutcome>, Option<u64>) = (Some(TaskOutcome::Failed), None);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunSummary {
	pub duration_ms: Option<u64>,
	pub name: String,
	pub outcome: Option<TaskOutcome>,
	pub process: Label,
	pub scope: Option<RunScope>,
}

pub(super) fn last_summary(run_dir: &Path) -> Option<(TaskOutcome, u64)> {
	let mut file = File::open(run_dir.join(EVENT_FILE_NAME)).ok()?;
	summary_of(&mut file)
}

#[must_use]
pub fn run_outcome(run_dir: &Path) -> Option<TaskOutcome> {
	last_summary(run_dir).map(|(outcome, _)| outcome)
}

pub(super) fn run_summary(root: &Path, id: &RunId, header: RunHeader) -> RunSummary {
	let name = id.to_string();
	let (outcome, duration_ms) = verdict(&root.join(&name));
	RunSummary {
		duration_ms,
		name,
		outcome,
		process: id.process().clone(),
		scope: header.scope,
	}
}

pub(super) fn summary_of(reader: &mut dyn LogSource) -> Option<(TaskOutcome, u64)> {
	backward_find(reader, SUMMARY_BLOCK_SIZE, SUMMARY_BYTE_LIMIT, &summary_in)
		.ok()
		.flatten()
}

const fn summarized(
	(outcome, duration_ms): (TaskOutcome, u64),
) -> (Option<TaskOutcome>, Option<u64>) {
	(Some(outcome), Some(duration_ms))
}

fn summary_in(line: &str) -> Option<(TaskOutcome, u64)> {
	let Event::Summary {
		cached: _cached,
		duration_ms,
		failed: _failed,
		outcome,
		passed: _passed,
		skipped: _skipped,
		total: _total,
		waiting: _waiting,
	} = decode(line).ok()?.event
	else {
		return None;
	};
	Some((outcome, duration_ms))
}

fn verdict(run_dir: &Path) -> (Option<TaskOutcome>, Option<u64>) {
	match last_summary(run_dir) {
		Some(last) => summarized(last),
		None if !matches!(is_live(run_dir), Ok(false)) => (None, None),
		None => last_summary(run_dir).map_or(WRITER_GONE, summarized),
	}
}
