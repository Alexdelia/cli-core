use std::time::Duration;

pub(crate) fn second(count: u64) -> Duration {
	Duration::from_secs(count)
}
