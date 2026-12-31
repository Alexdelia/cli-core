use std::io;

use jiff::Timestamp;

use super::entry_codec::{decoded, encoded, fitting_count};
use crate::place::{Place, retry_missing, touch};

pub(crate) fn change_record(
	place: &Place,
	change: &dyn Fn(Option<&[u8]>) -> Vec<u8>,
	now: Timestamp,
) -> io::Result<()> {
	update(place, now, &|entry_list| changed(entry_list, change))
}

fn changed(
	mut entry_list: Vec<Vec<u8>>,
	change: &dyn Fn(Option<&[u8]>) -> Vec<u8>,
) -> Option<Vec<Vec<u8>>> {
	let newest = change(entry_list.first().map(Vec::as_slice));
	if entry_list.first() == Some(&newest) {
		return None;
	}
	if let Some(first) = entry_list.first_mut() {
		*first = newest;
	} else {
		entry_list.push(newest);
	}
	let kept_count = fitting_count(&entry_list).max(1);
	entry_list.truncate(kept_count);
	Some(entry_list)
}

pub(crate) fn push_record(
	place: &Place,
	byte_list: &[u8],
	limit: usize,
	now: Timestamp,
) -> io::Result<()> {
	update(place, now, &|entry_list| {
		pushed(entry_list, byte_list, limit)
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
	let kept_count = fitting_count(&entry_list).max(1).min(limit);
	entry_list.truncate(kept_count);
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

fn update(
	place: &Place,
	now: Timestamp,
	next: &dyn Fn(Vec<Vec<u8>>) -> Option<Vec<Vec<u8>>>,
) -> io::Result<()> {
	retry_missing(|| {
		let _lock = place.exclusive()?;
		record_list(place, now).map_or_else(Err, |entry_list| {
			next(entry_list).map_or_else(
				|| refresh(place, now),
				|changed_list| place.replace_sealed(&encoded(&changed_list)),
			)
		})
	})
}
