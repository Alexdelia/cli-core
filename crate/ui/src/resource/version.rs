use serde::{Deserialize, Serialize};

use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const TEXT: StyleKey = StyleKey::new("version.text");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Version {
	pub text: String,
}

impl Leaf for Version {
	const PATH: &'static str = "version";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(TEXT, visible(&self.text).into_owned())]
	}
}

#[must_use]
pub fn version(text: &str) -> Fragment {
	Fragment::from(Version {
		text: text.to_owned(),
	})
}
