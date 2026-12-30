use jiff::{SignedDuration, Timestamp};

use crate::Key;

pub const LEDGER_LIMIT: usize = 0x2_0000;

pub(super) const LARGEST_LIMIT: usize = 0x80_0000;
const FAST_FILL: SignedDuration = SignedDuration::from_hours(720);
const MARK: u128 = 0x6c65_6467_6572_0000_0000_0000_0000_0000;
const SECOND_COUNT: i64 = 0x4_0000_0000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Capacity {
	limit: usize,
	since: Timestamp,
}

impl Capacity {
	pub(super) fn grown_for(self, record_count: usize, now: Timestamp) -> Option<Self> {
		let is_fast = now.duration_since(self.since).abs() <= FAST_FILL;
		record_count
			.checked_next_power_of_two()
			.filter(|limit| is_fast && *limit <= LARGEST_LIMIT)
			.map(|limit| Self { limit, since: now })
	}

	pub(super) const fn kept_count(self) -> usize {
		self.limit.div_euclid(2)
	}

	pub(super) const fn limit(self) -> usize {
		self.limit
	}

	pub(super) fn marked(record: Key) -> Option<Self> {
		u128::from_be_bytes(record.to_byte_array())
			.checked_sub(MARK)
			.and_then(|payload| i64::try_from(payload).ok())
			.map(|payload| Self {
				limit: usize::try_from(payload.div_euclid(SECOND_COUNT))
					.unwrap_or_default()
					.clamp(LEDGER_LIMIT, LARGEST_LIMIT),
				since: Timestamp::from_second(payload.rem_euclid(SECOND_COUNT)).unwrap_or_default(),
			})
	}

	pub(super) fn newest_mark(record_list: &[Key]) -> Option<Self> {
		record_list
			.iter()
			.rev()
			.find_map(|record| Self::marked(*record))
	}

	pub(super) fn settled_for(self, key_count: usize, now: Timestamp) -> Self {
		let needed = key_count
			.saturating_mul(2)
			.checked_next_power_of_two()
			.unwrap_or(LARGEST_LIMIT);
		Self {
			limit: self.limit.max(needed).min(LARGEST_LIMIT),
			since: now,
		}
	}

	pub(super) const fn since(since: Timestamp) -> Self {
		Self {
			limit: LEDGER_LIMIT,
			since,
		}
	}

	pub(super) fn to_mark(self) -> Key {
		let limit = i64::try_from(self.limit).unwrap_or_default();
		let payload = limit
			.saturating_mul(SECOND_COUNT)
			.saturating_add(self.since.as_second().max(0));
		Key::from_byte_array(
			MARK.saturating_add(u128::try_from(payload).unwrap_or_default())
				.to_be_bytes(),
		)
	}
}
