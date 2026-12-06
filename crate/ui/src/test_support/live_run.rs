use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::Path;

use rustix::fs::{FlockOperation, flock};
use tempfile::TempDir;

use super::event_text::event_text;
use crate::event::Record;

#[derive(Debug)]
pub(crate) struct LiveRun {
	dir: TempDir,
	lock: Option<File>,
}

impl LiveRun {
	pub(crate) fn append(&self, text: &str) {
		OpenOptions::new()
			.append(true)
			.open(self.path().join("events.jsonl"))
			.unwrap()
			.write_all(text.as_bytes())
			.unwrap();
	}

	pub(crate) fn append_record_list(&self, record_list: &[Record]) {
		self.append(&event_text(record_list));
	}

	pub(crate) fn end(&mut self) {
		self.lock = None;
	}

	pub(crate) fn path(&self) -> &Path {
		self.dir.path()
	}

	pub(crate) fn start(record_list: &[Record]) -> Self {
		let dir = tempfile::tempdir().unwrap();
		let lock = File::create(dir.path().join("run.lock")).unwrap();
		flock(&lock, FlockOperation::NonBlockingLockExclusive).unwrap();
		let run = Self {
			dir,
			lock: Some(lock),
		};
		let _event_file = File::create(run.path().join("events.jsonl")).unwrap();
		run.append_record_list(record_list);
		run
	}
}
