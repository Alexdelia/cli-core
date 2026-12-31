use std::time::Duration;

use clock::Clock;

use super::group_probe::GroupProbe;
use super::run_bound::RunBound;
use crate::runner::{Child, Leftover, LocalFuture};

const MOMENT_TO_END_BY_ITSELF: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LeftoverSight {
	Ending,
	Gone,
	Left,
}

pub(super) struct LeftoverEnd<'run> {
	is_ended: bool,
	moment_end: Duration,
	probe: GroupProbe,
	session_list: Option<&'run dyn Fn() -> Vec<u32>>,
	told_list: Vec<Leftover>,
}

impl<'run> LeftoverEnd<'run> {
	pub(super) fn due(&mut self) -> LocalFuture<'_, ()> {
		Box::pin(self.probe.due())
	}

	pub(super) const fn has_told(&self) -> bool {
		!self.told_list.is_empty()
	}

	pub(super) const fn in_its_moment(&self) -> bool {
		self.probe.waiting()
	}

	pub(super) fn into_told_list(self) -> Vec<Leftover> {
		self.told_list
	}

	pub(super) const fn is_ended(&self) -> bool {
		self.is_ended
	}

	pub(super) fn leader_ended<'look>(
		&'look mut self,
		child: &'look mut dyn Child,
		clock: &'look dyn Clock,
	) -> LocalFuture<'look, LeftoverSight> {
		self.moment_end = clock.elapsed().saturating_add(MOMENT_TO_END_BY_ITSELF);
		self.look(child, clock)
	}

	pub(super) fn look<'look>(
		&'look mut self,
		child: &'look mut dyn Child,
		clock: &'look dyn Clock,
	) -> LocalFuture<'look, LeftoverSight> {
		Box::pin(async move {
			if !self.is_ended {
				return LeftoverSight::Gone;
			}
			let is_over = clock.elapsed() >= self.moment_end;
			if is_over || !child.noted_alive() {
				let left_list = child.leftover(&self.session_list()).await;
				if left_list.is_empty() {
					self.probe = GroupProbe::default();
					return LeftoverSight::Gone;
				}
				if is_over {
					self.probe = GroupProbe::default();
					self.told_list = left_list;
					return LeftoverSight::Left;
				}
			}
			self.probe.restart(clock);
			LeftoverSight::Ending
		})
	}

	pub(super) fn of(bound: &RunBound<'run>) -> Self {
		Self {
			is_ended: bound.ends_leftover,
			moment_end: Duration::ZERO,
			probe: GroupProbe::default(),
			session_list: bound.session_list,
			told_list: Vec::new(),
		}
	}

	fn session_list(&self) -> Vec<u32> {
		self.session_list.map_or_default(|told| told())
	}

	pub(super) fn tell_session(&self, child: &mut dyn Child) {
		if self.is_ended {
			child.tell_session(&self.session_list());
		}
	}
}
