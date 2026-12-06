use serde::{Deserialize, Serialize};

use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const TEXT: StyleKey = StyleKey::new("value.text");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Value {
	pub text: String,
}

impl Leaf for Value {
	const PATH: &'static str = "value";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(TEXT, visible(&self.text).into_owned())]
	}
}

#[must_use]
pub fn value(text: &str) -> Fragment {
	Fragment::from(Value {
		text: text.to_owned(),
	})
}
