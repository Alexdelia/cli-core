use ::console::Style;

use crate::theme_entry::ThemeEntry;
use crate::tone::Tone;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShownSpan {
	entry: Option<&'static ThemeEntry>,
	highlighted: bool,
	text: String,
}

impl ShownSpan {
	pub(crate) fn look(&self, tone: Tone) -> Option<Style> {
		let look = self.entry.map(|entry| entry.style(tone));
		if self.highlighted {
			Some(look.unwrap_or_default().bold())
		} else {
			look
		}
	}

	pub(crate) fn looks_like(&self, other: &Self, highlighted: bool) -> bool {
		self.entry == other.entry && self.highlighted == highlighted
	}

	pub(crate) const fn new(entry: Option<&'static ThemeEntry>, text: String) -> Self {
		Self {
			entry,
			highlighted: false,
			text,
		}
	}

	pub(crate) fn push(&mut self, character: char) {
		self.text.push(character);
	}

	pub(crate) fn text(&self) -> &str {
		&self.text
	}

	pub(crate) fn with_highlight(self, highlighted: bool) -> Self {
		Self {
			highlighted,
			..self
		}
	}

	pub(crate) const fn with_text(&self, text: String) -> Self {
		Self {
			entry: self.entry,
			highlighted: self.highlighted,
			text,
		}
	}
}
