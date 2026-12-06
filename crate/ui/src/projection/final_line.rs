use super::channel::Channel;
use super::fit::Fit;
use crate::styled_line::StyledLine;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FinalLine {
	channel: Channel,
	fit: Fit,
	line: StyledLine,
}

impl FinalLine {
	pub(super) const fn channel(&self) -> Channel {
		self.channel
	}

	pub(super) const fn cut(line: StyledLine) -> Self {
		Self {
			channel: Channel::Main,
			fit: Fit::Cut,
			line,
		}
	}

	pub(super) const fn diagnostic(line: StyledLine) -> Self {
		Self {
			channel: Channel::Diagnostic,
			fit: Fit::Whole,
			line,
		}
	}

	pub(super) fn diagnostic_list(line_list: Vec<StyledLine>) -> Vec<Self> {
		line_list.into_iter().map(Self::diagnostic).collect()
	}

	pub(crate) const fn fit(&self) -> Fit {
		self.fit
	}

	pub(crate) fn into_line(self) -> StyledLine {
		self.line
	}

	pub(crate) const fn line(&self) -> &StyledLine {
		&self.line
	}

	pub(super) const fn whole(line: StyledLine) -> Self {
		Self {
			channel: Channel::Main,
			fit: Fit::Whole,
			line,
		}
	}
}
