#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RunCount {
	pub failed: u64,
	pub passed: u64,
	pub total: u64,
}
