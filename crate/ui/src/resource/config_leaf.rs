use serde::{Deserialize, Serialize};

use super::config::{KEY, SOURCE};
use super::visible_text::visible;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConfigKey(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ConfigSource(pub String);

impl Leaf for ConfigKey {
	const PATH: &'static str = "config.key";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(KEY, visible(&self.0).into_owned())]
	}
}

impl Leaf for ConfigSource {
	const PATH: &'static str = "config.source";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(SOURCE, visible(&self.0).into_owned())]
	}
}
