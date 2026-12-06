use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use jiff::Timestamp;

use super::entry::dir_name_list;
use super::liveness::is_live;
use super::run_id::RunId;
use crate::run_file_name::EVENT_FILE_NAME;

pub const DEFAULT_RETENTION: Duration = Duration::from_hours(168);

#[must_use]
pub fn expired(
	root: &Path,
	root_entry_list: &[OsString],
	now: Timestamp,
	keep: Duration,
	current: &Path,
) -> Vec<OsString> {
	let Ok(cutoff) = now.checked_sub(keep) else {
		return Vec::new();
	};
	root_entry_list
		.iter()
		.filter(|name| root.join(name) != current)
		.filter(|name| {
			name.to_str()
				.and_then(|text| text.parse::<RunId>().ok())
				.is_some_and(|id| last_activity(&root.join(name), &id) < cutoff)
		})
		.filter(|name| matches!(is_live(&root.join(name)), Ok(false)))
		.cloned()
		.collect()
}

#[must_use]
pub fn last_activity(run_dir: &Path, id: &RunId) -> Timestamp {
	let stamp = id.timestamp();
	fs::metadata(run_dir.join(EVENT_FILE_NAME))
		.and_then(|metadata| metadata.modified())
		.ok()
		.and_then(|modified| Timestamp::try_from(modified).ok())
		.map_or(stamp, |written| written.max(stamp))
}

pub fn sweep(root: &Path, now: Timestamp, keep: Duration, current: &Path) -> io::Result<usize> {
	let expired_list = expired(root, &dir_name_list(root)?, now, keep, current);
	let mut first_error = None;
	let mut removed: usize = 0;
	for name in &expired_list {
		match fs::remove_dir_all(root.join(name)) {
			Ok(()) => removed = removed.saturating_add(1),
			Err(error) => {
				let _first = first_error.get_or_insert(error);
			}
		}
	}
	first_error.map_or(Ok(removed), Err)
}
