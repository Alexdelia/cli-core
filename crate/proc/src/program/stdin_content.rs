use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

#[derive(Clone, PartialEq, Eq)]
pub(super) struct StdinContent(Arc<[u8]>);

impl StdinContent {
	pub(super) fn byte_list(&self) -> &[u8] {
		&self.0
	}

	pub(super) fn new(byte_list: Vec<u8>) -> Self {
		Self(byte_list.into())
	}
}

impl Debug for StdinContent {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("StdinContent")
			.field("byte_count", &self.0.len())
			.finish_non_exhaustive()
	}
}
