use std::fs::File;
use std::io;
use std::time::{Duration, SystemTime};

use jiff::Timestamp;

const REFRESH_AGE: Duration = Duration::from_hours(24);

pub(crate) fn age_cutoff(now: Timestamp, age: Duration) -> SystemTime {
	system_time(now)
		.checked_sub(age)
		.unwrap_or(SystemTime::UNIX_EPOCH)
}

pub(crate) fn refresh_if_old(file: &File, now: Timestamp) {
	let is_old = file
		.metadata()
		.and_then(|metadata| metadata.modified())
		.is_ok_and(|modified| modified < age_cutoff(now, REFRESH_AGE));
	if is_old {
		let _: Option<()> = touch(file, now).ok();
	}
}

pub(crate) fn touch(file: &File, now: Timestamp) -> io::Result<()> {
	file.set_modified(system_time(now))
}

fn system_time(at: Timestamp) -> SystemTime {
	SystemTime::try_from(at).unwrap_or(SystemTime::UNIX_EPOCH)
}
