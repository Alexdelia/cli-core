use super::RunCount;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportCount {
	pub cached: u64,
	pub run: RunCount,
	pub skipped: u64,
	pub waiting: u64,
}
