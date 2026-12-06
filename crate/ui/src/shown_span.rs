use ::console::Style;

use crate::sgr::ChildStyle;
use crate::shown_look::ShownLook;
use crate::theme_entry::ThemeEntry;
use crate::tone::Tone;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ShownSpan {
	highlighted: bool,
	look: ShownLook,
	text: String,
}

impl ShownSpan {
	pub(crate) const fn child(style: ChildStyle, text: String) -> Self {
		Self {
			highlighted: false,
			look: ShownLook::Child(style),
			text,
		}
	}

	pub(crate) fn into_text(self) -> String {
		self.text
	}

	pub(crate) fn look(&self, tone: Tone) -> Option<Style> {
		let look = self.look.style(tone);
		if self.highlighted {
			Some(look.unwrap_or_default().bold())
		} else {
			look
		}
	}

	pub(crate) fn looks_like(&self, other: &Self, highlighted: bool) -> bool {
		self.look == other.look && self.highlighted == highlighted
	}

	pub(crate) const fn new(entry: Option<&'static ThemeEntry>, text: String) -> Self {
		Self {
			highlighted: false,
			look: ShownLook::Theme(entry),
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
			highlighted: self.highlighted,
			look: self.look,
			text,
		}
	}
}
