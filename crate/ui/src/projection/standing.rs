use crate::fragment_flag::FragmentFlag;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Standing {
	Failing,
	Untouched,
}

impl Standing {
	pub(super) const fn of(flag: FragmentFlag) -> Option<Self> {
		match flag {
			FragmentFlag::Diagnostic { untouched: false } => Some(Self::Failing),
			FragmentFlag::Diagnostic { untouched: true } => Some(Self::Untouched),
			FragmentFlag::None | FragmentFlag::Secret => None,
		}
	}
}
