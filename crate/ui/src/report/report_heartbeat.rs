use std::time::Duration;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReportHeartbeat {
	pub after: Duration,
	pub every: Duration,
}
