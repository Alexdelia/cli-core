use ui::run_dir::RunScopeName;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppId {
	pub about: &'static str,
	pub env_prefix: &'static str,
	pub name: &'static str,
	pub scope: Option<RunScopeName>,
	pub version: &'static str,
}

impl AppId {
	#[must_use]
	pub fn variable(&self, suffix: &str) -> String {
		format!("{}_{suffix}", self.env_prefix)
	}
}
