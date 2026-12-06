use ::console::Style;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
	Bold,
	BoldDim,
	Dim,
	Italic,
	Regular,
	Reverse,
}

impl Weight {
	pub(crate) const fn on(self, style: Style) -> Style {
		match self {
			Self::Regular => style,
			Self::Bold => style.bold(),
			Self::Dim => style.dim(),
			Self::Italic => style.italic(),
			Self::BoldDim => style.bold().dim(),
			Self::Reverse => style.reverse(),
		}
	}
}
