use std::io;

use jiff::Timestamp;

use super::entry_codec::{decoded, encoded};
use crate::place::{Place, retry_missing, sealed, touch};

pub(crate) fn push_record(
	place: &Place,
	byte_list: &[u8],
	limit: usize,
	now: Timestamp,
) -> io::Result<()> {
	retry_missing(|| {
		let _lock = place.exclusive()?;
		record_list(place, now).map_or_else(Err, |entry_list| {
			pushed(entry_list, byte_list, limit).map_or_else(
				|| refresh(place, now),
				|changed_list| place.replace(&sealed(&encoded(&changed_list))),
			)
		})
	})
}

fn pushed(mut entry_list: Vec<Vec<u8>>, byte_list: &[u8], limit: usize) -> Option<Vec<Vec<u8>>> {
	let is_newest = entry_list.first().is_some_and(|newest| newest == byte_list);
	if is_newest && entry_list.len() <= limit {
		return None;
	}
	if !is_newest {
		entry_list.insert(0, byte_list.to_vec());
	}
	entry_list.truncate(limit);
	Some(entry_list)
}

pub(crate) fn record_list(place: &Place, now: Timestamp) -> io::Result<Vec<Vec<u8>>> {
	place.read_sealed(now).map(|found| {
		found
			.and_then(|content| decoded(&content))
			.unwrap_or_default()
	})
}

fn refresh(place: &Place, now: Timestamp) -> io::Result<()> {
	place
		.open()
		.map_or_else(Err, |found| found.map_or(Ok(()), |file| touch(&file, now)))
}
