use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::time_part::whole_second;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ElapsedSecond(pub u64);

impl Leaf for ElapsedSecond {
	const PATH: &'static str = "elapsed";

	fn span_list(&self) -> Vec<Span> {
		whole_second(self.0)
	}
}

#[must_use]
pub fn elapsed(elapsed: Duration) -> Fragment {
	Fragment::from(ElapsedSecond(elapsed.as_secs()))
}
