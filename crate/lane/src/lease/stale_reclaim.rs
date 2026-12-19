use std::fs;
use std::io;
use std::path::Path;

use lockfile::LockFile;

use super::lease_error::Failure;
use super::lease_holder::Holder;

fn holder_is_live(holder: &Holder) -> bool {
	proc::live_start_time(holder.pid()).is_some()
}

pub(super) fn reclaim_stale(path: &Path) -> Result<bool, Failure> {
	let text = match fs::read_to_string(path) {
		Ok(text) => text,
		Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
		Err(error) => return Err(Failure::io_at(path)(error)),
	};
	if text.is_empty() {
		return Ok(false);
	}
	let live = Holder::decode(&text).is_some_and(|holder| holder_is_live(&holder));
	if live {
		return Ok(false);
	}
	LockFile::remove_if_free(path).map_err(Failure::io_at(path))
}
