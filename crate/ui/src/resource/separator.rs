use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const ELLIPSIS: StyleKey = StyleKey::new("separator.ellipsis");
pub const SYMBOL: StyleKey = StyleKey::new("separator.symbol");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Separator {
	Arrow,
	Bar,
	Dollar,
	Ellipsis,
	Equals,
	Slash,
}

impl Leaf for Separator {
	const PATH: &'static str = "separator";

	fn span_list(&self) -> Vec<Span> {
		let symbol = match *self {
			Self::Arrow => "->",
			Self::Bar => "|",
			Self::Dollar => "$",
			Self::Ellipsis => return vec![Span::Mark { style: ELLIPSIS }],
			Self::Equals => "=",
			Self::Slash => "/",
		};
		vec![Span::text(SYMBOL, symbol)]
	}
}

#[must_use]
pub fn bar() -> Fragment {
	Fragment::from(Separator::Bar)
}

#[must_use]
pub fn dollar() -> Fragment {
	Fragment::from(Separator::Dollar)
}

#[must_use]
pub fn equals() -> Fragment {
	Fragment::from(Separator::Equals)
}

#[must_use]
pub fn slash() -> Fragment {
	Fragment::from(Separator::Slash)
}

#[must_use]
pub fn ellipsis() -> Fragment {
	Fragment::from(Separator::Ellipsis)
}

#[must_use]
pub fn arrow() -> Fragment {
	Fragment::from(Separator::Arrow)
}
