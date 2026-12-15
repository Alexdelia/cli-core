pub const DEFAULT_DIAGNOSTIC_LIMIT: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReportConfig {
	pub all: bool,
	pub diagnostic_limit: usize,
	pub verbose: bool,
}

impl Default for ReportConfig {
	fn default() -> Self {
		Self {
			all: false,
			diagnostic_limit: DEFAULT_DIAGNOSTIC_LIMIT,
			verbose: false,
		}
	}
}
