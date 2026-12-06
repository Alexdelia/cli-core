use serde::{Deserialize, Serialize};

use super::env::NAME;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const PHRASE: StyleKey = StyleKey::new("env.unset");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EnvUnset {
	pub name: String,
}

impl Leaf for EnvUnset {
	const PATH: &'static str = "env.unset";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::text(NAME, visible(&self.name).into_owned()),
			Span::text(PHRASE, " is not set"),
		]
	}
}

#[must_use]
pub fn env_unset(name: &str) -> Fragment {
	Fragment::from(EnvUnset {
		name: name.to_owned(),
	})
}
