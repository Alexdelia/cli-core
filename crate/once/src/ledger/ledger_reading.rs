use std::fs::File;
use std::io::{self, Seek as _, SeekFrom};

use jiff::Timestamp;

use super::extent::Extent;
use super::ledger_file::read;
use super::ledger_state::LedgerState;
use crate::Key;
use crate::place::{Place, is_old, refresh_if_old};

#[derive(Clone, Copy, Debug)]
pub(super) struct LedgerPosition {
	extent: Extent,
	last: Key,
	state: LedgerState,
}

#[derive(Debug)]
pub(super) struct LedgerReading {
	pub is_whole: bool,
	pub position: Option<LedgerPosition>,
	pub record_list: Vec<Key>,
}

impl LedgerReading {
	const ABSENT: Self = Self {
		is_whole: true,
		position: None,
		record_list: Vec::new(),
	};
}

fn grown(
	file: &File,
	extent: Extent,
	state: LedgerState,
	known: LedgerPosition,
) -> io::Result<Option<LedgerReading>> {
	if !state.has_grown_from(known.state) {
		return Ok(None);
	}
	let mut reader = file;
	reader
		.seek(SeekFrom::Start(known.extent.last_offset()))
		.and_then(|_offset| read(file, extent.after(known.extent.before_last())))
		.map(|record_list| {
			record_list
				.split_first()
				.filter(|&(first, _tail)| *first == known.last)
				.map(|(_first, tail)| LedgerReading {
					is_whole: false,
					position: Some(LedgerPosition {
						extent,
						last: tail.last().copied().unwrap_or(known.last),
						state,
					}),
					record_list: tail.to_vec(),
				})
		})
}

pub(super) fn load(place: &Place, now: Timestamp) -> io::Result<LedgerReading> {
	let Some(file) = place.open()? else {
		return Ok(LedgerReading::ABSENT);
	};
	refresh_if_old(&file, now);
	measured(&file).map_or_else(Err, |(extent, state)| whole(&file, extent, state))
}

fn measured(file: &File) -> io::Result<(Extent, LedgerState)> {
	file.metadata()
		.map(|metadata| (Extent::measured(&metadata), LedgerState::of(&metadata)))
}

pub(super) fn read_since(
	place: &Place,
	known: Option<LedgerPosition>,
) -> io::Result<Option<LedgerReading>> {
	let Some(file) = place.open()? else {
		return Ok(Some(LedgerReading::ABSENT));
	};
	measured(&file).map_or_else(Err, |(extent, state)| {
		if known.is_some_and(|position| position.state == state) {
			return Ok(None);
		}
		known
			.map_or(Ok(None), |position| grown(&file, extent, state, position))
			.map_or_else(Err, |tail| {
				tail.map_or_else(|| whole(&file, extent, state), Ok)
					.map(Some)
			})
	})
}

pub(crate) fn young_state(place: &Place, now: Timestamp) -> io::Result<Option<LedgerState>> {
	let Some(file) = place.open()? else {
		return Ok(None);
	};
	file.metadata()
		.map(|metadata| (!is_old(&metadata, now)).then(|| LedgerState::of(&metadata)))
}

fn whole(file: &File, extent: Extent, state: LedgerState) -> io::Result<LedgerReading> {
	let mut reader = file;
	reader
		.rewind()
		.and_then(|()| read(file, extent))
		.map(|record_list| LedgerReading {
			is_whole: true,
			position: record_list.last().map(|last| LedgerPosition {
				extent,
				last: *last,
				state,
			}),
			record_list,
		})
}
