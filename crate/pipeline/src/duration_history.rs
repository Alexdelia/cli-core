use std::collections::BTreeMap;
use std::fs;
use std::io::{self, ErrorKind, Write as _};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tempfile::NamedTempFile;

use crate::TaskId;

const KEPT_SUCCESS_COUNT: usize = 10;

#[derive(Debug, Default, Deserialize, Serialize)]
pub struct DurationHistory {
	took_list: BTreeMap<String, Vec<Duration>>,
}

impl DurationHistory {
	pub fn load(path: &Path) -> io::Result<Self> {
		match fs::read(path) {
			Ok(byte_list) => Ok(serde_json::from_slice(&byte_list).unwrap_or_default()),
			Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
			Err(error) => Err(error),
		}
	}

	pub fn record_success(&mut self, id: &TaskId, took: Duration) {
		let took_list = self.took_list.entry(id.to_string()).or_default();
		took_list.push(took);
		let excess = took_list.len().saturating_sub(KEPT_SUCCESS_COUNT);
		took_list.drain(..excess).for_each(drop);
	}

	pub fn save(&self, path: &Path) -> io::Result<()> {
		let dir = path
			.parent()
			.ok_or_else(|| io::Error::new(ErrorKind::InvalidInput, "history path has no parent"))?;
		fs::create_dir_all(dir)?;
		serde_json::to_vec(self)
			.map_err(io::Error::from)
			.map_or_else(Err, |byte_list| write_atomic(dir, path, &byte_list))
	}

	#[must_use]
	pub fn typical(&self, id: &TaskId) -> Option<Duration> {
		self.took_list.get(&id.to_string()).and_then(|took_list| {
			let mut recent: Vec<Duration> = took_list
				.iter()
				.rev()
				.take(KEPT_SUCCESS_COUNT)
				.copied()
				.collect();
			recent.sort();
			recent.get(recent.len().div_euclid(2)).copied()
		})
	}
}

fn write_atomic(dir: &Path, path: &Path, byte_list: &[u8]) -> io::Result<()> {
	let temporary = NamedTempFile::new_in(dir)?;
	temporary
		.as_file()
		.write_all(byte_list)
		.map_or_else(Err, |()| {
			temporary.persist(path).map(drop).map_err(io::Error::from)
		})
}
