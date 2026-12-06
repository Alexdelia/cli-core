use serde::{Deserialize, Serialize};

use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const SHORT: StyleKey = StyleKey::new("cache_key.short");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CacheKey {
	pub short: String,
}

impl Leaf for CacheKey {
	const PATH: &'static str = "cache_key";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(SHORT, visible(&self.short).into_owned())]
	}
}

#[must_use]
pub fn cache_key(short: &str) -> Fragment {
	Fragment::from(CacheKey {
		short: short.to_owned(),
	})
}
