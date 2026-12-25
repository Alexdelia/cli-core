use std::fs::File;
use std::io::{self, Read as _};
use std::os::unix::fs::FileExt as _;

use jiff::Timestamp;
use lockfile::{OpenMode, open_lock};

use super::extent::Extent;
use super::key_set::KeySet;
use crate::Key;
use crate::place::{Place, refresh_if_old};

pub const LEDGER_LIMIT: usize = 0x2_0000;
const KEPT_COUNT: usize = LEDGER_LIMIT.div_euclid(2);

pub(super) fn append(place: &Place, key_list: &[Key]) -> io::Result<()> {
	let _lock = place.exclusive()?;
	open_lock(place.path(), OpenMode::Existing)
		.map_or_else(Err, |file| append_locked(place, &file, key_list))
}

fn append_locked(place: &Place, file: &File, key_list: &[Key]) -> io::Result<()> {
	Extent::of(file).map_or_else(Err, |extent| {
		if extent.record_count().saturating_add(key_list.len()) > LEDGER_LIMIT {
			compact(place, file, extent, key_list)
		} else {
			file.set_len(extent.byte_count()).map_or_else(Err, |()| {
				file.write_all_at(&encoded(key_list), extent.byte_count())
			})
		}
	})
}

fn compact(place: &Place, file: &File, extent: Extent, key_list: &[Key]) -> io::Result<()> {
	read(file, extent).map_or_else(Err, |stored_list| {
		place.replace(&encoded(&newest(&stored_list, key_list)))
	})
}

fn decoded(byte_list: &[u8]) -> Vec<Key> {
	let (record_list, _partial_tail) = byte_list.as_chunks();
	record_list
		.iter()
		.copied()
		.map(Key::from_byte_array)
		.collect()
}

fn encoded(key_list: &[Key]) -> Vec<u8> {
	key_list
		.iter()
		.flat_map(|key| key.to_byte_array())
		.collect()
}

pub(super) fn load(place: &Place, now: Timestamp) -> io::Result<Vec<Key>> {
	let Some(file) = place.open()? else {
		return Ok(Vec::new());
	};
	refresh_if_old(&file, now);
	Extent::of(&file).map_or_else(Err, |extent| read(&file, extent))
}

fn newest(stored_list: &[Key], key_list: &[Key]) -> Vec<Key> {
	let mut seen = KeySet::default();
	let mut kept_list: Vec<Key> = stored_list
		.iter()
		.chain(key_list)
		.rev()
		.filter(|key| seen.insert(**key))
		.take(KEPT_COUNT)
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
