use std::time::Duration;

use crate::Estimate;

const SHORT_BELOW: Duration = Duration::from_secs(1);

#[must_use]
pub fn estimate_from(typical: Option<Duration>, elapsed: Duration) -> Estimate {
	match typical {
		None => Estimate::Unknown,
		Some(median) if median < SHORT_BELOW => Estimate::Short,
		Some(median) => Estimate::Remaining(median.saturating_sub(elapsed)),
	}
}
