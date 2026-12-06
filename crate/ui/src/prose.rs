use serde::{Deserialize, Serialize};

use crate::fragment_flag::FragmentFlag;
use crate::prose_part::ProsePart;

#[macro_export]
macro_rules! prose {
	($format:literal $(, $argument:expr)* $(,)?) => {{
		const _: () = assert!(
			$crate::macro_support::accepts($format, <[&str]>::len(&[$(stringify!($argument)),*])),
			"prose! needs one fragment argument per placeholder and no stray brace"
		);
		$crate::macro_support::interleave($format, [$($crate::Fragment::from($argument)),*])
	}};
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prose(Vec<ProsePart>);

impl Prose {
	pub(crate) fn flag_list(&self) -> impl Iterator<Item = FragmentFlag> {
		self.0.iter().cloned().filter_map(ProsePart::flag)
	}

	pub(crate) fn into_part_list(self) -> Vec<ProsePart> {
		self.0
	}

	pub(crate) const fn new(part_list: Vec<ProsePart>) -> Self {
		Self(part_list)
	}

	pub(crate) fn redacted(&self) -> Self {
		Self(self.0.iter().cloned().map(ProsePart::redacted).collect())
	}
}
