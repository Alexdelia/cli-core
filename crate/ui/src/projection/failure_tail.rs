use crate::styled_line::StyledLine;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct FailureTail {
	line_list: Vec<StyledLine>,
	shown: u64,
	total: u64,
}

impl FailureTail {
	pub(crate) fn into_line_list(self) -> Vec<StyledLine> {
		self.line_list
	}

	pub(super) fn new(line_list: Vec<StyledLine>, total: u64) -> Self {
		Self {
			shown: u64::try_from(line_list.len()).unwrap_or(u64::MAX),
			line_list,
			total,
		}
	}

	pub(crate) const fn shown(&self) -> u64 {
		self.shown
	}

	pub(crate) const fn total(&self) -> u64 {
		self.total
	}
}
