use std::time::Duration;

use crate::{Estimate, PartEstimate};

struct Fixed(Estimate);

impl PartEstimate for Fixed {
	fn remaining(&self, _elapsed: Duration) -> Estimate {
		self.0
	}
}

#[test]
fn part_estimate_reports_its_remaining() {
	let part: &dyn PartEstimate = &Fixed(Estimate::Short);
	assert_eq!(part.remaining(Duration::ZERO), Estimate::Short);
}
