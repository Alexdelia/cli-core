use crate::fragment::Fragment;
use crate::joint::Joint;
use crate::prose::Prose;
use crate::shown_text::ShownText;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
	Fragment(Fragment),
	Joint(Joint),
	Prose(Prose),
	Shown(ShownText),
}

impl Piece {
	pub(crate) fn redacted(self) -> Self {
		match self {
			Self::Fragment(fragment) => Self::Fragment(fragment.redacted()),
			Self::Joint(joint) => Self::Joint(joint),
			Self::Prose(prose) => Self::Prose(prose.redacted()),
			Self::Shown(shown) => Self::Shown(shown),
		}
	}
}
