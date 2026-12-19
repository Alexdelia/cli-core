use std::time::Duration;

#[must_use]
pub fn eta_duration(finished: usize, total: usize, elapsed: Duration) -> Option<Duration> {
	if finished == 0 || total == 0 || elapsed.is_zero() {
		return None;
	}
	if finished >= total {
		return Some(Duration::ZERO);
	}
	let remaining = total.saturating_sub(finished);
	let elapsed_nanos = elapsed.as_nanos();
	let finished_nanos = u128::try_from(finished).unwrap_or(u128::MAX);
	let remaining_nanos = u128::try_from(remaining).unwrap_or(u128::MAX);
	let eta_nanos = elapsed_nanos
		.saturating_mul(remaining_nanos)
		.checked_div(finished_nanos)
		.unwrap_or(u128::MAX);
	Some(u64::try_from(eta_nanos).map_or(Duration::MAX, Duration::from_nanos))
}

#[must_use]
pub fn rate_per_second(finished: usize, elapsed: Duration) -> Option<f64> {
	if finished == 0 || elapsed.is_zero() {
		return None;
	}
	let finished_count = u32::try_from(finished).ok()?;
	let seconds = elapsed.as_secs_f64();
	Some(f64::from(finished_count) / seconds)
}
