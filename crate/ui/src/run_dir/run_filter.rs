use super::run_id::RunId;
use super::scope_filter::ScopeFilter;
use crate::resource::Label;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunFilter {
	pub process: Option<Label>,
	pub scope: ScopeFilter,
}

impl RunFilter {
	pub(super) fn accepts_process(&self, id: &RunId) -> bool {
		self.process
			.as_ref()
			.is_none_or(|process| process == id.process())
	}
}
