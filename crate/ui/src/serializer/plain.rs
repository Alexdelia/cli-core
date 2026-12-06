use super::Serializer;
use crate::glyph::GlyphMode;
use crate::render::render_line;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::styled_line::StyledLine;
use crate::theme::Theme;

#[derive(Clone, Copy, Debug)]
pub struct Plain {
	theme: &'static Theme,
}

impl Plain {
	#[must_use]
	pub const fn new(theme: &'static Theme) -> Self {
		Self { theme }
	}
}

impl Serializer for Plain {
	fn line(&self, line: &StyledLine) -> String {
		render_line(line, self.theme, GlyphMode::Ascii)
			.iter()
			.flat_map(ShownGroup::span_list)
			.map(ShownSpan::text)
			.collect()
	}
}
