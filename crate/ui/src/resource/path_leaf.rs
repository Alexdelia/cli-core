use serde::{Deserialize, Serialize};

use super::path::{FILE, LOG};
use super::visible_text::visible;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PathFile(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PathLog(pub String);

impl Leaf for PathFile {
	const PATH: &'static str = "path.file";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(FILE, visible(&self.0).into_owned())]
	}
}

impl Leaf for PathLog {
	const PATH: &'static str = "path.log";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(LOG, visible(&self.0).into_owned())]
	}
}
