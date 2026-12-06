use ::console::Style;

use crate::sgr::ChildStyle;
use crate::theme_entry::ThemeEntry;
use crate::tone::Tone;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShownLook {
	Child(ChildStyle),
	Theme(Option<&'static ThemeEntry>),
}

impl ShownLook {
	pub(crate) fn style(self, tone: Tone) -> Option<Style> {
		match self {
			Self::Child(child) => Some(child.to_console()),
			Self::Theme(entry) => entry.map(|themed| themed.style(tone)),
		}
	}
}
