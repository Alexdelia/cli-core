use std::fs::File;
use std::io::{self, Read as _};
use std::os::unix::fs::FileExt as _;

use jiff::Timestamp;
use lockfile::{OpenMode, open_lock};

use super::capacity::Capacity;
use super::extent::Extent;
use super::key_set::KeySet;
use crate::Key;
use crate::place::{Place, refresh_if_old};

pub(super) fn append(
	place: &Place,
	key_list: &[Key],
	capacity: Capacity,
	now: Timestamp,
) -> io::Result<Capacity> {
	let _lock = place.exclusive()?;
	open_lock(place.path(), OpenMode::Existing).map_or_else(Err, |file| {
		Extent::of(&file).map_or_else(Err, |extent| {
			let started = extent.is_empty();
			let held = if started {
				Capacity::since(now)
			} else {
				capacity
			};
			if extent.record_count_with(key_list) > held.limit() {
				append_over(place, &file, extent, key_list, held, now)
			} else if started {
				write_after(&file, extent, &with_mark(key_list, held)).map(|()| held)
			} else {
				write_after(&file, extent, key_list).map(|()| held)
			}
		})
	})
}

fn append_over(
	place: &Place,
	file: &File,
	extent: Extent,
	key_list: &[Key],
	capacity: Capacity,
	now: Timestamp,
) -> io::Result<Capacity> {
	read(file, extent).map_or_else(Err, |stored_list| {
		let stored = Capacity::newest_mark(&stored_list).unwrap_or(capacity);
		let record_count = extent.record_count_with(key_list);
		if record_count <= stored.limit() {
			return write_after(file, extent, key_list).map(|()| stored);
		}
		stored
			.grown_for(record_count.saturating_add(1), now)
			.map_or_else(
				|| compact(place, &stored_list, key_list, stored, now),
				|grown| write_after(file, extent, &with_mark(key_list, grown)).map(|()| grown),
			)
	})
}

fn compact(
	place: &Place,
	stored_list: &[Key],
	key_list: &[Key],
	stored: Capacity,
	now: Timestamp,
) -> io::Result<Capacity> {
	let settled = stored.settled_for(key_list.len(), now);
	let kept_list = newest(stored_list, key_list, settled.kept_count());
	place
		.replace(&encoded(&with_mark(&kept_list, settled)))
		.map(|()| settled)
}

fn decoded(byte_list: &[u8]) -> Vec<Key> {
	let (record_list, _partial_tail) = byte_list.as_chunks();
	record_list
		.iter()
		.copied()
		.map(Key::from_byte_array)
		.collect()
}

fn encoded(record_list: &[Key]) -> Vec<u8> {
	record_list
		.iter()
		.flat_map(|record| record.to_byte_array())
		.collect()
}

pub(super) fn load(place: &Place, now: Timestamp) -> io::Result<Vec<Key>> {
	let Some(file) = place.open()? else {
		return Ok(Vec::new());
	};
	refresh_if_old(&file, now);
	Extent::of(&file).map_or_else(Err, |extent| read(&file, extent))
}

fn newest(stored_list: &[Key], key_list: &[Key], kept_count: usize) -> Vec<Key> {
	let mut seen = KeySet::default();
	let mut kept_list: Vec<Key> = stored_list
		.iter()
		.chain(key_list)
		.rev()
		.filter(|record| Capacity::marked(**record).is_none() && seen.insert(**record))
		.take(kept_count)
		.copied()
		.collect();
	kept_list.reverse();
	kept_list
}

pub(super) fn read(file: &File, extent: Extent) -> io::Result<Vec<Key>> {
	let mut byte_list = Vec::new();
	file.take(extent.byte_count())
		.read_to_end(&mut byte_list)
		.map(|_| decoded(&byte_list))
}

fn with_mark(key_list: &[Key], capacity: Capacity) -> Vec<Key> {
	[key_list, &[capacity.to_mark()]].concat()
}

fn write_after(file: &File, extent: Extent, record_list: &[Key]) -> io::Result<()> {
	file.set_len(extent.byte_count()).map_or_else(Err, |()| {
		file.write_all_at(&encoded(record_list), extent.byte_count())
	})
}
