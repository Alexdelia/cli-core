use std::path::Path;

use super::LineShape;
use super::spacing::space_joined;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::{keyword, path};
use crate::styled_line::StyledLine;
use crate::tone::Tone;

#[must_use]
pub fn report_detail_content(fragment_list: &[Fragment], _shape: LineShape) -> StyledLine {
	StyledLine {
		piece_list: space_joined(fragment_list.iter().cloned()).collect(),
		tone: Tone::Normal,
	}
}

#[must_use]
pub fn report_detail_header(header: &Fragment, _shape: LineShape) -> StyledLine {
	StyledLine {
		piece_list: vec![
			Piece::Fragment(keyword::error()),
			Piece::Joint(Joint::Colon),
			Piece::Joint(Joint::Space),
			Piece::Fragment(header.clone()),
		],
		tone: Tone::Normal,
	}
}

#[must_use]
pub fn report_detail_location(location: &str, _shape: LineShape) -> StyledLine {
	StyledLine {
		piece_list: vec![
			Piece::Fragment(path::file(Path::new(location))),
			Piece::Joint(Joint::Colon),
		],
		tone: Tone::Normal,
	}
}
