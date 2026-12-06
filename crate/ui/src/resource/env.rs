use serde::{Deserialize, Serialize};

use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const EQUALS: StyleKey = StyleKey::new("env.equals");
pub const NAME: StyleKey = StyleKey::new("env.name");
pub const VALUE: StyleKey = StyleKey::new("env.value");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Env {
	pub name: String,
	pub value: String,
}

impl Leaf for Env {
	const PATH: &'static str = "env";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::text(NAME, visible(&self.name).into_owned()),
			Span::text(EQUALS, "="),
			Span::text(VALUE, visible(&self.value).into_owned()),
		]
	}
}

#[must_use]
pub fn env(name: &str, value: &str) -> Fragment {
	Fragment::from(Env {
		name: name.to_owned(),
		value: value.to_owned(),
	})
}
