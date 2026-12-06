use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const FAILED: StyleKey = StyleKey::new("tally.failed");
pub const PASSED: StyleKey = StyleKey::new("tally.passed");
pub const TOTAL: StyleKey = StyleKey::new("tally.total");
pub const ZERO: StyleKey = StyleKey::new("tally.zero");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tally {
	Failed(u64),
	Passed(u64),
	Total(u64),
}

impl Leaf for Tally {
	const PATH: &'static str = "tally";

	fn span_list(&self) -> Vec<Span> {
		let (count, nonzero_style) = match *self {
			Self::Failed(count) => (count, FAILED),
			Self::Passed(count) => (count, PASSED),
			Self::Total(count) => (count, TOTAL),
		};
		let style = if count == 0 { ZERO } else { nonzero_style };
		vec![Span::text(style, count.to_string())]
	}
}

#[must_use]
pub fn passed(count: u64) -> Fragment {
	Fragment::from(Tally::Passed(count))
}

#[must_use]
pub fn failed(count: u64) -> Fragment {
	Fragment::from(Tally::Failed(count))
}

#[must_use]
pub fn total(count: u64) -> Fragment {
	Fragment::from(Tally::Total(count))
}
