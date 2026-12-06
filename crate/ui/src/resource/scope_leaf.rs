use serde::{Deserialize, Serialize};

use super::scope::LABEL;
use super::visible_text::visible;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ScopeLabel(pub String);

impl Leaf for ScopeLabel {
	const PATH: &'static str = "scope.label";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(LABEL, visible(&self.0).into_owned())]
	}
}
