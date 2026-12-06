use super::Serializer;
use crate::glyph::GlyphMode;
use crate::render::render_line;
use crate::shown_group::ShownGroup;
use crate::styled_line::StyledLine;
use crate::theme::Theme;

const CLOSE: &str = "{/}";

#[derive(Clone, Copy, Debug)]
pub struct Markup {
	theme: &'static Theme,
}

impl Markup {
	#[must_use]
	pub const fn new(theme: &'static Theme) -> Self {
		Self { theme }
	}
}

impl Serializer for Markup {
	fn line(&self, line: &StyledLine) -> String {
		render_line(line, self.theme, GlyphMode::Ascii)
			.iter()
			.map(tagged)
			.collect()
	}
}

fn tagged(group: &ShownGroup) -> String {
	let text: String = group
		.span_list()
		.iter()
		.map(|span| escaped(span.text()))
		.collect();
	match group.path() {
		Some(path) => format!("{{{path}}}{text}{CLOSE}"),
		None => text,
	}
}

fn escaped(text: &str) -> String {
	text.replace('{', "{{").replace('}', "}}")
}
