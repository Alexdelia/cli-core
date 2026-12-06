use std::iter;

use super::LineShape;
use crate::event::Notice;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::prose::Prose;
use crate::resource::keyword;
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn warn(notice: &Notice, shape: LineShape) -> Vec<StyledLine> {
	notice_line_list(keyword::warning(), notice, shape)
}

#[must_use]
pub fn error(notice: &Notice, shape: LineShape) -> Vec<StyledLine> {
	notice_line_list(keyword::error(), notice, shape)
}

fn notice_line_list(head: Fragment, notice: &Notice, shape: LineShape) -> Vec<StyledLine> {
	let first = StyledLine {
		piece_list: keyword_line(head, &notice.prose),
		tone: Tone::Normal,
	};
	iter::once(first)
		.chain(notice.help.iter().map(|help| help_line(help, shape)))
		.collect()
}

fn help_line(help: &Prose, shape: LineShape) -> StyledLine {
	let indent = match shape {
		LineShape::Log => Vec::new(),
		LineShape::Terminal => vec![Piece::Joint(Joint::Space), Piece::Joint(Joint::Space)],
	};
	StyledLine {
		piece_list: indent
			.into_iter()
			.chain(keyword_line(keyword::help(), help))
			.collect(),
		tone: Tone::Normal,
	}
}

fn keyword_line(head: Fragment, prose: &Prose) -> Vec<Piece> {
	vec![
		Piece::Fragment(head),
		Piece::Joint(Joint::Colon),
		Piece::Joint(Joint::Space),
		Piece::Prose(prose.clone()),
	]
}
