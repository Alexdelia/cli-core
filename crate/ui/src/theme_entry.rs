use ::console::Style;

use crate::hue::Hue;
use crate::mark::Mark;
use crate::meaning::Meaning;
use crate::style_key::StyleKey;
use crate::tone::Tone;
use crate::weight::Weight;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeEntry {
	pub hue: Hue,
	pub key: StyleKey,
	pub mark: Mark,
	pub meaning: Meaning,
	pub weight: Weight,
}

impl ThemeEntry {
	const fn hue_style(&self) -> Style {
		match self.hue.color() {
			Some(color) => Style::new().fg(color),
			None => Style::new(),
		}
	}

	pub(crate) const fn style(&self, tone: Tone) -> Style {
		match tone {
			Tone::Normal => self.weight.on(self.hue_style()),
			Tone::Pending => self.hue_style().dim().italic(),
		}
	}
}
