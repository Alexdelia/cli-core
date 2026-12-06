use serde::{Deserialize, Serialize};

use super::count::DONE;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct OneTimeCode {
	pub digit_string: String,
}

impl Leaf for OneTimeCode {
	const PATH: &'static str = "one_time_code";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(DONE, visible(&self.digit_string).into_owned())]
	}
}

#[must_use]
pub fn one_time_code(digit_string: &str) -> Fragment {
	Fragment::from(OneTimeCode {
		digit_string: digit_string.to_owned(),
	})
}
