use std::time::Duration;

use crate::StopSwitch;

pub(crate) struct RunningTask {
	pub started_at: Duration,
	pub switch: StopSwitch,
}
