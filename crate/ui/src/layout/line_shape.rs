use crate::console::Mode;
use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::piece::Piece;
use crate::resource::Outcome;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineShape {
	Log,
	Terminal,
}

impl LineShape {
	pub(crate) const fn column_joint(self) -> Joint {
		match self {
			Self::Log => Joint::Space,
			Self::Terminal => Joint::Tab,
		}
	}

	pub(crate) fn lead(self, outcome: Outcome) -> Vec<Piece> {
		let mut piece_list = vec![Piece::Fragment(Fragment::from(outcome))];
		if self == Self::Terminal {
			piece_list.push(Piece::Joint(Joint::Pad(outcome.style())));
		}
		piece_list.push(Piece::Joint(Joint::Space));
		piece_list
	}

	#[must_use]
	pub const fn of(mode: Mode) -> Self {
		if mode.live { Self::Terminal } else { Self::Log }
	}
}
