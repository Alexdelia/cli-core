use ::console::Color;

use super::indexed_color::indexed_color;

const BASIC_COUNT: u8 = 8;

pub(super) const BACKGROUND: Layer = Layer {
	bright: 100,
	extended: 48,
	normal: 40,
};
pub(super) const FOREGROUND: Layer = Layer {
	bright: 90,
	extended: 38,
	normal: 30,
};

#[derive(Clone, Copy, Debug)]
pub(super) struct Layer {
	bright: u8,
	extended: u8,
	normal: u8,
}

impl Layer {
	pub(super) fn decode(self, code: u8) -> Option<Color> {
		basic_offset(code, self.normal)
			.or_else(|| {
				basic_offset(code, self.bright).map(|offset| offset.saturating_add(BASIC_COUNT))
			})
			.map(indexed_color)
	}

	pub(super) const fn extended(self) -> u8 {
		self.extended
	}
}

fn basic_offset(code: u8, start: u8) -> Option<u8> {
	code.checked_sub(start)
		.filter(|&offset| offset < BASIC_COUNT)
}
