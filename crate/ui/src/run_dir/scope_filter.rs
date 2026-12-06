use std::path::Path;

use super::run_header::run_header;
use crate::event::RunScope;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeFilter {
	Any,
	Inside(String),
	Outside,
}

impl ScopeFilter {
	pub(super) fn accepts(&self, scope: Option<&RunScope>) -> bool {
		match self.clone() {
			Self::Any => true,
			Self::Inside(path) => scope.is_some_and(|run_scope| run_scope.path == path),
			Self::Outside => scope.is_none(),
		}
	}

	pub(super) fn accepts_run(&self, run_dir: &Path) -> bool {
		*self == Self::Any
			|| run_header(run_dir).is_some_and(|header| self.accepts(header.scope.as_ref()))
	}
}
