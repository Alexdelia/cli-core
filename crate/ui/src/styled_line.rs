use crate::piece::Piece;
use crate::tone::Tone;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyledLine {
	pub piece_list: Vec<Piece>,
	pub tone: Tone,
}

impl StyledLine {
	#[must_use]
	pub fn redacted(&self) -> Self {
		Self {
			piece_list: self
				.piece_list
				.iter()
				.cloned()
				.map(Piece::redacted)
				.collect(),
			tone: self.tone,
		}
	}
}
