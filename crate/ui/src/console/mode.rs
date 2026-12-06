use super::StreamColor;
use crate::event::Stream;
use crate::glyph::GlyphMode;
use crate::layout::LineShape;
use crate::serializer::{Ansi, Markup, Plain, Serializer};
use crate::theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mode {
	pub color: StreamColor,
	pub glyph: GlyphMode,
	pub live: bool,
	pub markup: bool,
	pub stderr_shape: LineShape,
	pub theme: &'static Theme,
}

impl Mode {
	pub(crate) const fn color_on(self, stream: Stream) -> bool {
		match stream {
			Stream::Stderr => self.color.stderr,
			Stream::Stdout => self.color.stdout,
		}
	}

	pub(crate) const fn glyph_on(self, stream: Stream) -> GlyphMode {
		let shape = match stream {
			Stream::Stderr => self.stderr_shape,
			Stream::Stdout => LineShape::of(self),
		};
		match shape {
			LineShape::Terminal if !self.markup && self.color_on(stream) => self.glyph,
			LineShape::Log | LineShape::Terminal => GlyphMode::Ascii,
		}
	}

	pub(crate) fn serializer(self, stream: Stream) -> Box<dyn Serializer> {
		if self.markup {
			Box::new(Markup::new(self.theme))
		} else if self.color_on(stream) {
			Box::new(Ansi::new(self.theme, self.glyph_on(stream), true))
		} else {
			Box::new(Plain::new(self.theme))
		}
	}
}
