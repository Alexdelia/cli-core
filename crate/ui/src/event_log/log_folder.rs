use std::fs;
use std::path::{Path, PathBuf};

use super::event_opener::EventOpener;
use super::event_writer::EventWriter;
use super::log_loss::LogLoss;
use super::run_lock::RunLock;
use crate::run_dir::{CreateError, RunId, create, point_latest};

const NEVER_WRITABLE: &str = "/proc";

pub(super) struct LogFolder {
	pub event_writer: EventWriter,
	pub lock: Option<RunLock>,
	pub loss: LogLoss,
	pub run_dir: PathBuf,
}

impl LogFolder {
	pub(super) fn create(root: &Path, id: RunId, event_opener: &EventOpener) -> Self {
		let never_written = Path::new(NEVER_WRITABLE).join(id.to_string());
		created(root, id, event_opener).unwrap_or_else(|error| Self {
			event_writer: EventWriter::lost(),
			lock: None,
			loss: LogLoss::refused(&error),
			run_dir: never_written,
		})
	}
}

fn created(root: &Path, id: RunId, event_opener: &EventOpener) -> Result<LogFolder, CreateError> {
	let (_id, run_dir) = create(root, id)?;
	let prepared =
		prepare(root, &run_dir, event_opener).inspect_err(|_failure| discard(&run_dir))?;
	let (event_writer, lock) = prepared;
	Ok(LogFolder {
		event_writer,
		lock: Some(lock),
		loss: LogLoss::default(),
		run_dir,
	})
}

fn discard(run_dir: &Path) {
	let _discarded = fs::remove_dir_all(run_dir);
}

fn prepare(
	root: &Path,
	run_dir: &Path,
	event_opener: &EventOpener,
) -> Result<(EventWriter, RunLock), CreateError> {
	let writer = event_opener(run_dir).map_err(CreateError::creating(run_dir))?;
	let lock = RunLock::hold(run_dir).map_err(CreateError::creating(run_dir))?;
	point_latest(root, run_dir).map_err(CreateError::creating(root))?;
	Ok((EventWriter::new(writer), lock))
}
