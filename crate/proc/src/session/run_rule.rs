use std::time::Duration;

use super::leftover_rule::LeftoverRule;
use super::run_bound::RunBound;
use super::run_hook::RunHook;
use super::stop_watch::StopWatch;

pub(super) struct RunRule<'run> {
	pub grace: Option<Duration>,
	pub hook: RunHook<'run>,
	pub leftover: LeftoverRule<'run>,
	pub stop_watch: StopWatch<'run>,
}

impl<'run> From<RunBound<'run>> for RunRule<'run> {
	fn from(bound: RunBound<'run>) -> Self {
		Self {
			grace: bound.grace,
			hook: bound.hook,
			leftover: LeftoverRule::of(&bound),
			stop_watch: StopWatch::new(bound.limit, bound.stopped),
		}
	}
}
