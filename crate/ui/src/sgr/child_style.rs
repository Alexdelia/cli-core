use ::console::{Color, Style};
use anstyle_parse::Params;

use super::attribute::Attribute;
use super::attribute_set::AttributeSet;
use super::console_style::console_style;
use super::parameter::apply_parameter;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ChildStyle {
	attribute: AttributeSet,
	bg: Option<Color>,
	fg: Option<Color>,
}

impl ChildStyle {
	pub(crate) fn apply(&mut self, params: &Params) {
		apply_parameter(self, params);
	}

	pub(super) const fn attribute(self) -> AttributeSet {
		self.attribute
	}

	pub(super) const fn bg(self) -> Option<Color> {
		self.bg
	}

	pub(super) const fn fg(self) -> Option<Color> {
		self.fg
	}

	pub(super) const fn insert(&mut self, attribute: Attribute) {
		self.attribute.insert(attribute);
	}

	pub(super) const fn remove(&mut self, attribute: Attribute) {
		self.attribute.remove(attribute);
	}

	pub(super) fn reset(&mut self) {
		*self = Self::default();
	}

	pub(super) const fn set_bg(&mut self, bg: Option<Color>) {
		self.bg = bg;
	}

	pub(super) const fn set_fg(&mut self, fg: Option<Color>) {
		self.fg = fg;
	}

	pub(crate) fn to_console(self) -> Style {
		console_style(self)
	}
}
