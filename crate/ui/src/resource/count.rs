use std::iter;

use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const DONE: StyleKey = StyleKey::new("count.done");
pub const TOTAL: StyleKey = StyleKey::new("count.total");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Count {
	pub done: u64,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub total: Option<u64>,
}

impl Leaf for Count {
	const PATH: &'static str = "count";

	fn span_list(&self) -> Vec<Span> {
		let done = Span::text(DONE, self.done.to_string());
		let total = self
			.total
			.map(|total| Span::text(TOTAL, format!("/{total}")));
		iter::once(done).chain(total).collect()
	}
}

#[must_use]
pub fn count(done: u64, total: u64) -> Fragment {
	Fragment::from(Count {
		done,
		total: Some(total),
	})
}

#[must_use]
pub fn number(value: u64) -> Fragment {
	Fragment::from(Count {
		done: value,
		total: None,
	})
}
