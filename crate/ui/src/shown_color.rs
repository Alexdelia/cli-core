use crate::hue::Hue;
use crate::theme_entry::ThemeEntry;
use crate::weight::Weight;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShownColor {
	Default,
	Dim,
	Hue(Hue),
	Reverse,
}

impl ShownColor {
	#[must_use]
	pub const fn of(entry: &ThemeEntry) -> Self {
		match (entry.hue, entry.weight) {
			(Hue::Default, Weight::Dim | Weight::BoldDim) => Self::Dim,
			(Hue::Default, Weight::Regular | Weight::Bold | Weight::Italic) => Self::Default,
			(Hue::Default, Weight::Reverse) => Self::Reverse,
			(hue, _) => Self::Hue(hue),
		}
	}
}
