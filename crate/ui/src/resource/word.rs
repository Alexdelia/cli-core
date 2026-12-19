use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const PHRASE: StyleKey = StyleKey::new("word.phrase");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
	Cancelled,
	Eta,
	More,
	NotTouchedByThisBranch,
}

impl Word {
	const fn text(self) -> &'static str {
		match self {
			Self::Cancelled => "cancelled",
			Self::Eta => "ETA",
			Self::More => "more",
			Self::NotTouchedByThisBranch => "not touched by this branch",
		}
	}
}

impl Leaf for Word {
	const PATH: &'static str = "word";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(PHRASE, self.text())]
	}
}

#[must_use]
pub fn cancelled() -> Fragment {
	Fragment::from(Word::Cancelled)
}

#[must_use]
pub fn eta() -> Fragment {
	Fragment::from(Word::Eta)
}

#[must_use]
pub fn more() -> Fragment {
	Fragment::from(Word::More)
}

#[must_use]
pub fn not_touched_by_this_branch() -> Fragment {
	Fragment::from(Word::NotTouchedByThisBranch)
}
