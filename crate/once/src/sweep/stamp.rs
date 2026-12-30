use std::fs;
use std::io;
use std::path::Path;

use jiff::{SignedDuration, Timestamp};

use super::tree::is_plain_dir;
use crate::place::{open_regular, read_bounded, replace, retry_missing};

const SWEEP_PERIOD: SignedDuration = SignedDuration::from_hours(24);

pub(super) const STAMP_NAME: &str = "sweep";

pub(super) fn remove(version_dir: &Path) {
	if is_plain_dir(version_dir) {
		let _: Option<()> = fs::remove_file(version_dir.join(STAMP_NAME)).ok();
	}
}

pub(super) fn stamp(version_dir: &Path, now: Timestamp) -> io::Result<()> {
	retry_missing(|| {
		if is_plain_dir(version_dir) {
			replace(
				version_dir,
				&version_dir.join(STAMP_NAME),
				now.to_string().as_bytes(),
			)
		} else {
			Ok(())
		}
	})
}

fn last_sweep(version_dir: &Path) -> Option<Timestamp> {
	if !is_plain_dir(version_dir) {
		return None;
	}
	let file = open_regular(&version_dir.join(STAMP_NAME)).ok().flatten()?;
	let byte_list = read_bounded(&file).ok().flatten()?;
	str::from_utf8(&byte_list).ok()?.parse().ok()
}

pub(crate) fn sweep_due(version_dir: &Path, now: Timestamp) -> bool {
	last_sweep(version_dir).is_none_or(|last| {
		let age = now.duration_since(last);
		age.is_negative() || age > SWEEP_PERIOD
	})
}
