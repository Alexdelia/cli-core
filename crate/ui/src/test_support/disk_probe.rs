use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use crate::run_dir::LATEST;
use crate::run_file_name::EVENT_FILE_NAME;

#[derive(Clone, Debug)]
pub(crate) struct DiskProbe {
	event_file: PathBuf,
	sighting_list: Arc<Mutex<Vec<(String, String)>>>,
}

impl DiskProbe {
	pub(crate) fn sighting_list(&self) -> Vec<(String, String)> {
		self.sighting_list.lock().unwrap().clone()
	}

	pub(crate) fn watching(root: &Path) -> Self {
		Self {
			event_file: root.join(LATEST).join(EVENT_FILE_NAME),
			sighting_list: Arc::default(),
		}
	}
}

impl Write for DiskProbe {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		let on_disk = fs::read_to_string(&self.event_file).unwrap_or_default();
		let last_record = on_disk.lines().last().unwrap_or_default().to_owned();
		let written = String::from_utf8_lossy(buf).into_owned();
		self.sighting_list
			.lock()
			.unwrap_or_else(PoisonError::into_inner)
			.push((written, last_record));
		Ok(buf.len())
	}
}
