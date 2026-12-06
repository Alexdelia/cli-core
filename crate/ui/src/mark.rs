use crate::glyph::GlyphMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
	pub nerd: Option<&'static str>,
	pub word: Option<&'static str>,
}

impl Mark {
	#[must_use]
	pub const fn new(nerd: &'static str, word: &'static str) -> Self {
		Self {
			nerd: Some(nerd),
			word: Some(word),
		}
	}

	#[must_use]
	pub const fn none() -> Self {
		Self {
			nerd: None,
			word: None,
		}
	}

	#[must_use]
	pub const fn prefix(nerd: &'static str) -> Self {
		Self {
			nerd: Some(nerd),
			word: None,
		}
	}

	pub(crate) fn symbol(self, glyph: GlyphMode) -> Option<&'static str> {
		match glyph {
			GlyphMode::Nerd => self.nerd.or(self.word),
			GlyphMode::Ascii => self.word,
		}
	}
}
