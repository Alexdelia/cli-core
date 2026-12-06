use std::time::Duration;

use crate::Estimate;

#[must_use]
pub fn keeps_running(estimate: Estimate, finish_within: Duration, followed: bool) -> bool {
	followed
		|| match estimate {
			Estimate::Short => true,
			Estimate::Unknown => false,
			Estimate::Remaining(remaining) => remaining <= finish_within,
		}
}
