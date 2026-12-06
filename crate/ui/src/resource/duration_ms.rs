use serde::{Deserialize, Serialize};

use super::time_part::{TimeUnit, gap, part, whole_second};
use crate::leaf::Leaf;
use crate::span::Span;

const SECOND: u64 = 1000;
const SECOND_ONLY_FROM: u64 = 3 * SECOND;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DurationMs(pub u64);

impl Leaf for DurationMs {
	const PATH: &'static str = "duration";

	fn span_list(&self) -> Vec<Span> {
		let millisecond = self.0;
		match millisecond {
			SECOND_ONLY_FROM.. => whole_second(millisecond.div_euclid(SECOND)),
			SECOND.. => [
				part(TimeUnit::Second, millisecond.div_euclid(SECOND).to_string()),
				vec![gap()],
				part(
					TimeUnit::Millisecond,
					format!("{:03}", millisecond.rem_euclid(SECOND)),
				),
			]
			.concat(),
			_ => part(TimeUnit::Millisecond, millisecond.to_string()),
		}
	}
}
