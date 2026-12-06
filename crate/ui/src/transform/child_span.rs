use super::carriage_return::is_visible;
use crate::sgr::ChildStyle;
use crate::shown_span::ShownSpan;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ChildSpan {
	style: ChildStyle,
	text: String,
}

impl ChildSpan {
	pub(super) fn char_count(&self) -> usize {
		self.text.chars().count()
	}

	pub(super) fn into_shown(self) -> ShownSpan {
		ShownSpan::child(self.style, self.text)
	}

	pub(super) fn is_visible(&self) -> bool {
		is_visible(&self.text)
	}

	pub(super) fn last_char_start(&self, char_count: usize) -> (usize, usize) {
		self.text
			.char_indices()
			.rev()
			.take(char_count)
			.fold((0, self.text.len()), |(walked, _), (index, _)| {
				(walked.saturating_add(1), index)
			})
	}

	pub(super) const fn new(style: ChildStyle, text: String) -> Self {
		Self { style, text }
	}

	pub(super) fn split_off(&mut self, at: usize) -> Self {
		Self {
			style: self.style,
			text: self.text.split_off(at),
		}
	}

	pub(super) fn without_head(mut self, char_count: usize) -> Result<Self, usize> {
		match self.text.char_indices().nth(char_count) {
			Some((index, _)) => {
				self.text.replace_range(..index, "");
				Ok(self)
			}
			None => Err(char_count.saturating_sub(self.char_count())),
		}
	}
}
