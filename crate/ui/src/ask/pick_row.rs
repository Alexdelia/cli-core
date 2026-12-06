use crate::cell_width::cell_width;
use crate::fragment::Fragment;
use crate::glyph::GlyphMode;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::render::render_fragment;
use crate::resource::pick;
use crate::shown_group::ShownGroup;
use crate::shown_span::ShownSpan;
use crate::shown_text::ShownText;
use crate::styled_line::StyledLine;
use crate::theme::Theme;
use crate::tone::Tone;

pub(crate) const POINTER_WIDTH: usize = 2;

pub(crate) struct PickRow {
	group: ShownGroup,
}

impl PickRow {
	fn cut(&self, matched: &[usize], width: usize) -> ShownGroup {
		let end_column = POINTER_WIDTH.saturating_add(width);
		let mut column = POINTER_WIDTH;
		let mut kept_list: Vec<ShownSpan> = Vec::new();
		let char_list = self
			.group
			.span_list()
			.iter()
			.flat_map(|span| span.text().chars().map(move |character| (span, character)));
		for (index, (span, character)) in char_list.enumerate() {
			column = column.saturating_add(cell_width(character, column));
			if column > end_column {
				break;
			}
			let highlighted = matched.contains(&index);
			match kept_list.last_mut() {
				Some(last) if last.looks_like(span, highlighted) => last.push(character),
				_ => kept_list.push(
					span.with_text(String::from(character))
						.with_highlight(highlighted),
				),
			}
		}
		self.group.with_span_list(kept_list)
	}

	pub(crate) fn line(&self, active: bool, matched: &[usize], width: usize) -> StyledLine {
		let marker = if active {
			Piece::Fragment(pick::pointer())
		} else {
			Piece::Joint(Joint::Space)
		};
		StyledLine {
			piece_list: vec![
				marker,
				Piece::Joint(Joint::Space),
				Piece::Shown(ShownText::new(vec![self.cut(matched, width)])),
			],
			tone: if active { Tone::Normal } else { Tone::Pending },
		}
	}

	pub(crate) fn new(item: &Fragment, theme: &'static Theme, glyph: GlyphMode) -> Self {
		Self {
			group: render_fragment(item.clone(), theme, glyph),
		}
	}

	pub(crate) fn text(&self) -> String {
		self.group.span_list().iter().map(ShownSpan::text).collect()
	}
}
