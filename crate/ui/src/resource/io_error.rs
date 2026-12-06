use std::io;

use serde::{Deserialize, Serialize};

use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const MESSAGE: StyleKey = StyleKey::new("io_error.message");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct IoError {
	pub message: String,
}

impl Leaf for IoError {
	const PATH: &'static str = "io_error";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(MESSAGE, visible(&self.message).into_owned())]
	}
}

#[must_use]
pub fn io_error(error: &io::Error) -> Fragment {
	Fragment::from(IoError {
		message: error.to_string(),
	})
}
