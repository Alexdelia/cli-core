use serde::{Deserialize, Serialize};

use super::path::FILE;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::fragment_flag::FragmentFlag;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const MESSAGE: StyleKey = StyleKey::new("diagnostic.message");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Diagnostic {
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub line: Option<u32>,
	pub message: String,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub path: Option<String>,
	#[serde(skip)]
	pub untouched: bool,
}

impl Leaf for Diagnostic {
	const PATH: &'static str = "diagnostic";

	fn flag(&self) -> FragmentFlag {
		FragmentFlag::Diagnostic {
			untouched: self.untouched,
		}
	}

	fn span_list(&self) -> Vec<Span> {
		let location = self
			.line
			.map_or_else(String::new, |line| format!(":{line}"));
		let message = visible(&self.message);
		self.path.as_deref().map_or_else(
			|| vec![Span::text(MESSAGE, message.as_ref())],
			|path| {
				vec![
					Span::text(FILE, visible(path).into_owned()),
					Span::text(MESSAGE, format!("{location}: {message}")),
				]
			},
		)
	}
}

#[must_use]
pub fn diagnostic(path: Option<&str>, line: Option<u32>, message: &str) -> Fragment {
	Fragment::from(Diagnostic {
		line,
		message: message.to_owned(),
		path: path.map(str::to_owned),
		untouched: false,
	})
}

#[must_use]
pub fn untouched(path: Option<&str>, line: Option<u32>, message: &str) -> Fragment {
	Fragment::from(Diagnostic {
		line,
		message: message.to_owned(),
		path: path.map(str::to_owned),
		untouched: true,
	})
}
