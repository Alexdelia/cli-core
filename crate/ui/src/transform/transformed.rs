use crate::sgr::ChildStyle;
use crate::shown_text::ShownText;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Transformed {
	end: ChildStyle,
	line: Option<ShownText>,
}

impl Transformed {
	pub(crate) const fn end(&self) -> ChildStyle {
		self.end
	}

	pub(crate) fn into_line(self) -> Option<ShownText> {
		self.line
	}

	pub(super) const fn new(end: ChildStyle, line: Option<ShownText>) -> Self {
		Self { end, line }
	}
}
