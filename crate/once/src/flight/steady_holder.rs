use std::io;

use super::FlightHolder;

pub(super) const PROBE_COUNT: usize = 64;
pub(super) const STEADY_COUNT: usize = 4;

pub(super) fn steady_holder(
	mut current_holder: impl FnMut() -> io::Result<Option<FlightHolder>>,
) -> io::Result<Option<FlightHolder>> {
	let mut last = None;
	let mut repeat_count = 0_usize;
	for _ in 0..PROBE_COUNT {
		let current = current_holder()?;
		repeat_count = if current == last {
			repeat_count.saturating_add(1)
		} else {
			1
		};
		if current.is_none() || repeat_count == STEADY_COUNT {
			return Ok(current);
		}
		last = current;
	}
	Ok(Some(FlightHolder::Unnamed))
}
