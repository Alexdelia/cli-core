use ::console::Color;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hue {
	Black,
	Blue,
	Cyan,
	Default,
	Green,
	Magenta,
	Red,
	True(u8, u8, u8),
	White,
	Yellow,
}

impl Hue {
	pub(crate) const fn color(self) -> Option<Color> {
		match self {
			Self::Default => None,
			Self::Black => Some(Color::Black),
			Self::Blue => Some(Color::Blue),
			Self::Cyan => Some(Color::Cyan),
			Self::Green => Some(Color::Green),
			Self::Magenta => Some(Color::Magenta),
			Self::Red => Some(Color::Red),
			Self::True(red, green, blue) => Some(Color::TrueColor(red, green, blue)),
			Self::White => Some(Color::White),
			Self::Yellow => Some(Color::Yellow),
		}
	}
}
