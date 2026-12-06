use serde::{Deserialize, Serialize};

use super::ready::PORT;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Address {
	pub url: String,
}

impl Leaf for Address {
	const PATH: &'static str = "address";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(PORT, visible(&self.url).into_owned())]
	}
}

#[must_use]
pub fn address(url: &str) -> Fragment {
	Fragment::from(Address {
		url: url.to_owned(),
	})
}
