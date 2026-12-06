use ::console::Style;

use crate::theme_entry::ThemeEntry;
use crate::tone::Tone;

pub(crate) struct ShownSpan {
	entry: Option<&'static ThemeEntry>,
	text: String,
}

impl ShownSpan {
	pub(crate) fn look(&self, tone: Tone) -> Option<Style> {
		self.entry.map(|entry| entry.style(tone))
	}

	pub(crate) const fn new(entry: Option<&'static ThemeEntry>, text: String) -> Self {
		Self { entry, text }
	}

	pub(crate) fn text(&self) -> &str {
		&self.text
	}
}
