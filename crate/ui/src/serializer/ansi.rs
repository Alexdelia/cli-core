use ::console::Style;

use super::Serializer;
use super::paint::paint;
use crate::glyph::GlyphMode;
use crate::render::render_line;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::styled_line::StyledLine;
use crate::theme::Theme;
use crate::tone::Tone;

#[derive(Clone, Copy, Debug)]
pub struct Ansi {
	color: bool,
	glyph: GlyphMode,
	theme: &'static Theme,
}

impl Ansi {
	pub(crate) const fn glyph(&self) -> GlyphMode {
		self.glyph
	}

	#[must_use]
	pub const fn new(theme: &'static Theme, glyph: GlyphMode, color: bool) -> Self {
		Self {
			color,
			glyph,
			theme,
		}
	}

	fn paint_run(&self, out: &mut String, look: Option<&Style>, text: &str) {
		match look {
			Some(style) => out.push_str(&paint(style, text, self.color)),
			None => out.push_str(text),
		}
	}

	pub(crate) fn span_line(&self, span_list: &[ShownSpan], tone: Tone) -> String {
		let mut out = String::new();
		let mut active = None;
		let mut run_text = String::new();
		for span in span_list {
			let look = span.look(tone);
			if look != active {
				self.paint_run(&mut out, active.as_ref(), &run_text);
				run_text.clear();
				active = look;
			}
			run_text.push_str(span.text());
		}
		self.paint_run(&mut out, active.as_ref(), &run_text);
		out
	}

	pub(crate) const fn theme(&self) -> &'static Theme {
		self.theme
	}
}

impl Serializer for Ansi {
	fn line(&self, line: &StyledLine) -> String {
		let span_list: Vec<ShownSpan> = render_line(line, self.theme, self.glyph)
			.into_iter()
			.flat_map(ShownGroup::into_span_list)
			.collect();
		self.span_line(&span_list, line.tone)
	}
}
