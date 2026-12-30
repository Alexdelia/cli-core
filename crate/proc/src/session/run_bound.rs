use std::fmt::{self, Debug, Formatter};
use std::time::Duration;

use super::run_hook::RunHook;
use crate::runner::LocalFuture;

#[derive(Default)]
pub struct RunBound<'bound> {
	pub ends_leftover: bool,
	pub grace: Option<Duration>,
	pub hook: RunHook<'bound>,
	pub limit: Option<Duration>,
	pub session_list: Option<&'bound dyn Fn() -> Vec<u32>>,
	pub stopped: Option<LocalFuture<'bound, ()>>,
}

impl Debug for RunBound<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("RunBound")
			.field("limit", &self.limit)
			.finish_non_exhaustive()
	}
}

impl<'bound> From<RunHook<'bound>> for RunBound<'bound> {
	fn from(hook: RunHook<'bound>) -> Self {
		Self {
			hook,
			..Self::default()
		}
	}
}
