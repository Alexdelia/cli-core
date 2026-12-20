use std::time::Duration;

pub(crate) fn millisecond(count: u64) -> Duration {
	Duration::from_millis(count)
}
