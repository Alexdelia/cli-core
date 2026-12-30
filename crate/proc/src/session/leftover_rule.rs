use super::run_bound::RunBound;
use crate::runner::{Child, Leftover, LocalFuture};

pub(super) struct LeftoverRule<'run> {
	is_ended: bool,
	session_list: Option<&'run dyn Fn() -> Vec<u32>>,
}

impl<'run> LeftoverRule<'run> {
	pub(super) const fn is_ended(&self) -> bool {
		self.is_ended
	}

	pub(super) fn look<'look>(
		&'look self,
		child: &'look mut dyn Child,
		is_forced: bool,
	) -> LocalFuture<'look, Vec<Leftover>> {
		Box::pin(async move {
			if !self.is_ended {
				return Vec::new();
			}
			let session_list = self.session_list.map_or_default(|told| told());
			if is_forced {
				child.tell_session(&session_list);
				return Vec::new();
			}
			child.leftover(&session_list).await
		})
	}

	pub(super) const fn of(bound: &RunBound<'run>) -> Self {
		Self {
			is_ended: bound.ends_leftover,
			session_list: bound.session_list,
		}
	}
}
