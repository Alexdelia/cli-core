use serde::{Deserialize, Serialize};

use super::debug::{MESSAGE, TARGET};
use super::visible_text::visible;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DebugMessage(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DebugTarget(pub String);

impl Leaf for DebugMessage {
	const PATH: &'static str = "debug.message";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(MESSAGE, visible(&self.0).into_owned())]
	}
}

impl Leaf for DebugTarget {
	const PATH: &'static str = "debug.target";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(TARGET, visible(&self.0).into_owned())]
	}
}
