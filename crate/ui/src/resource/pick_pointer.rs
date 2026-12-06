use serde::{Deserialize, Serialize};

use super::pick::POINTER;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PickPointer;

impl Leaf for PickPointer {
	const PATH: &'static str = "pick.pointer";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::Mark { style: POINTER }]
	}
}
