use std::thread;
use std::time::{Duration, Instant};

const NANOSECOND_PER_SECOND: u128 = 1_000_000_000;

pub(crate) struct Pace {
	rate: u64,
	start: Instant,
}

impl Pace {
	pub(crate) fn start(rate: u64) -> Self {
		Self {
			start: Instant::now(),
			rate,
		}
	}

	pub(crate) fn wait_for(&self, line: u64) {
		thread::sleep(wait(self.start.elapsed(), line, self.rate));
	}
}

pub(crate) fn due_line(elapsed: Duration, rate: u64) -> u64 {
	saturate(
		elapsed
			.as_nanos()
			.saturating_mul(u128::from(rate))
			.checked_div(NANOSECOND_PER_SECOND)
			.unwrap_or(u128::MAX),
	)
}

fn due_at(line: u64, rate: u64) -> Duration {
	Duration::from_nanos(saturate(
		u128::from(line)
			.saturating_mul(NANOSECOND_PER_SECOND)
			.checked_div(u128::from(rate))
			.unwrap_or(u128::MAX),
	))
}

pub(crate) fn wait(elapsed: Duration, line: u64, rate: u64) -> Duration {
	if line > due_line(elapsed, rate) {
		due_at(line, rate).saturating_sub(elapsed)
	} else {
		Duration::ZERO
	}
}

fn saturate(value: u128) -> u64 {
	u64::try_from(value).unwrap_or(u64::MAX)
}
