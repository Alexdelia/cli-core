use crate::fragment::Fragment;
use crate::glyph::GlyphMode;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::prose_part::ProsePart;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::span::Span;
use crate::style_key::StyleKey;
use crate::styled_line::StyledLine;
use crate::theme::Theme;
use crate::visible_char::{is_escaped, push_visible};

pub(crate) fn render_line(
	line: &StyledLine,
	theme: &'static Theme,
	glyph: GlyphMode,
) -> Vec<ShownGroup> {
	line.piece_list
		.iter()
		.cloned()
		.flat_map(|piece| render_piece(piece, theme, glyph))
		.collect()
}

fn render_piece(piece: Piece, theme: &'static Theme, glyph: GlyphMode) -> Vec<ShownGroup> {
	match piece {
		Piece::Fragment(fragment) => vec![render_fragment(fragment, theme, glyph)],
		Piece::Joint(joint) => vec![ShownGroup::untagged(joint_text(joint, theme, glyph))],
		Piece::Prose(prose) => prose
			.into_part_list()
			.into_iter()
			.map(|part| match part {
				ProsePart::Fragment(fragment) => render_fragment(fragment, theme, glyph),
				ProsePart::Text(text) => ShownGroup::untagged(text),
			})
			.collect(),
		Piece::Shown(shown) => shown.into_group_list(),
	}
}

pub(crate) fn render_fragment(
	fragment: Fragment,
	theme: &'static Theme,
	glyph: GlyphMode,
) -> ShownGroup {
	let path = fragment.path().to_owned();
	let span_list = fragment
		.into_span_list()
		.into_iter()
		.filter_map(|span| render_span(span, theme, glyph))
		.collect();
	ShownGroup::tagged(path, span_list)
}

fn render_span(span: Span, theme: &'static Theme, glyph: GlyphMode) -> Option<ShownSpan> {
	let (entry, text) = match span {
		Span::Mark { style } => (
			theme.entry(style.as_str()),
			mark_text(theme, &style, glyph).to_owned(),
		),
		Span::Pad { style } => (None, padding(theme, &style, glyph)),
		Span::Prefix { style } => (
			theme.entry(style.as_str()),
			prefix_text(theme, &style, glyph),
		),
		Span::Text { style, text } => (theme.entry(style.as_str()), visible_with_tab(text)),
	};
	let shown = !text.is_empty();
	shown.then_some(ShownSpan::new(entry, text))
}

fn visible_with_tab(text: String) -> String {
	if !text
		.chars()
		.any(|character| character != '\t' && is_escaped(character))
	{
		return text;
	}
	let mut visible = String::with_capacity(text.len());
	for character in text.chars() {
		if character == '\t' {
			visible.push(character);
		} else {
			push_visible(&mut visible, character);
		}
	}
	visible
}

fn mark_text<'key>(theme: &'static Theme, style: &'key StyleKey, glyph: GlyphMode) -> &'key str {
	theme
		.entry(style.as_str())
		.and_then(|entry| entry.mark.symbol(glyph))
		.unwrap_or_else(|| style.last_segment())
}

fn prefix_text(theme: &'static Theme, style: &StyleKey, glyph: GlyphMode) -> String {
	match glyph {
		GlyphMode::Ascii => String::new(),
		GlyphMode::Nerd => theme
			.entry(style.as_str())
			.and_then(|entry| entry.mark.nerd)
			.map_or_default(|nerd| format!("{nerd} ")),
	}
}

fn joint_text(joint: Joint, theme: &'static Theme, glyph: GlyphMode) -> String {
	match joint {
		Joint::Colon => ":".to_owned(),
		Joint::Pad(style) => padding(theme, &style, glyph),
		Joint::Space => " ".to_owned(),
		Joint::Tab => "\t".to_owned(),
	}
}

fn padding(theme: &'static Theme, style: &StyleKey, glyph: GlyphMode) -> String {
	match glyph {
		GlyphMode::Ascii => {
			let word_width = mark_text(theme, style, glyph).len();
			" ".repeat(theme.mark_column(style).saturating_sub(word_width))
		}
		GlyphMode::Nerd => String::new(),
	}
}
