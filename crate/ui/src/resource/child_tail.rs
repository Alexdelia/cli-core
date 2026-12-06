use serde::{Deserialize, Serialize};

use super::separator::SYMBOL;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

const JOINT: &str = " | ";

pub const LINE: StyleKey = StyleKey::new("child_tail.line");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ChildTail {
	pub line_list: Vec<String>,
}

impl Leaf for ChildTail {
	const PATH: &'static str = "child_tail";

	fn span_list(&self) -> Vec<Span> {
		let mut span_list = Vec::new();
		for (index, line) in self.line_list.iter().enumerate() {
			if index > 0 {
				span_list.push(Span::text(SYMBOL, JOINT));
			}
			span_list.push(Span::text(LINE, visible(line).into_owned()));
		}
		span_list
	}
}

#[must_use]
pub fn child_tail(line_list: &[String]) -> Fragment {
	Fragment::from(ChildTail {
		line_list: line_list.to_vec(),
	})
}
