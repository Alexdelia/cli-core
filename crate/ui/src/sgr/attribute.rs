#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Attribute {
	Blink,
	Bold,
	Dim,
	Hidden,
	Inverse,
	Italic,
	Strike,
	Underline,
}

impl Attribute {
	pub(super) const ALL: [Self; 8] = [
		Self::Bold,
		Self::Dim,
		Self::Italic,
		Self::Underline,
		Self::Blink,
		Self::Inverse,
		Self::Hidden,
		Self::Strike,
	];

	pub(super) const fn bit(self) -> u8 {
		match self {
			Self::Bold => 0b0000_0001,
			Self::Dim => 0b0000_0010,
			Self::Italic => 0b0000_0100,
			Self::Underline => 0b0000_1000,
			Self::Blink => 0b0001_0000,
			Self::Inverse => 0b0010_0000,
			Self::Hidden => 0b0100_0000,
			Self::Strike => 0b1000_0000,
		}
	}

	pub(super) const fn code(self) -> u8 {
		match self {
			Self::Bold => 1,
			Self::Dim => 2,
			Self::Italic => 3,
			Self::Underline => 4,
			Self::Blink => 5,
			Self::Inverse => 7,
			Self::Hidden => 8,
			Self::Strike => 9,
		}
	}

	pub(super) fn from_code(code: u8) -> Option<Self> {
		Self::ALL
			.into_iter()
			.find(|attribute| attribute.code() == code)
	}
}
