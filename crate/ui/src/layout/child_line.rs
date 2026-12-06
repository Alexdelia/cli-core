use super::LineShape;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::{self, Label, separator};
use crate::styled_line::StyledLine;

#[must_use]
pub fn child_line(label: &Label, line: StyledLine, shape: LineShape) -> StyledLine {
	match shape {
		LineShape::Log => {
			let mut piece_list = vec![
				Piece::Fragment(resource::label(label.clone())),
				Piece::Joint(Joint::Space),
				Piece::Fragment(separator::bar()),
				Piece::Joint(Joint::Space),
			];
			piece_list.extend(line.piece_list);
			StyledLine {
				piece_list,
				tone: line.tone,
			}
		}
		LineShape::Terminal => line,
	}
}
