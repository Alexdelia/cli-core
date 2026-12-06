use std::time::Duration;

use crate::Estimate;

pub trait PartEstimate {
	fn remaining(&self, elapsed: Duration) -> Estimate;
}
