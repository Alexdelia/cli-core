use serde::{Deserialize, Serialize};

use super::env::NAME;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct EnvName {
	pub name: String,
}

impl Leaf for EnvName {
	const PATH: &'static str = "env.name";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(NAME, visible(&self.name).into_owned())]
	}
}

#[must_use]
pub fn env_name(name: &str) -> Fragment {
	Fragment::from(EnvName {
		name: name.to_owned(),
	})
}
