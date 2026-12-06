use jiff::{SignedDuration, Timestamp};

use crate::event_log::TaskStart;
use crate::resource::Label;

pub const START_SECOND: i64 = 1_792_762_212;
pub const START: Timestamp = Timestamp::constant(START_SECOND, 0);

#[must_use]
pub fn at(millisecond: i64) -> Timestamp {
	START
		.saturating_add(SignedDuration::from_millis(millisecond))
		.unwrap_or(START)
}

#[must_use]
pub const fn task_start(label: Label) -> TaskStart {
	TaskStart {
		command: None,
		invocation: None,
		label,
	}
}
