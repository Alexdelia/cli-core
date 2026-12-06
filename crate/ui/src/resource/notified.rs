use serde::{Deserialize, Serialize};

use super::command::ARGV;
use super::outcome::Outcome;
use super::visible_text::visible;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

const WORD_TEXT: &str = "notified";

pub const SCOPE: StyleKey = StyleKey::new("scope.label");
pub const WORD: StyleKey = StyleKey::new("notified.word");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notified {
	pub command: String,
	pub scope: Option<String>,
	pub verdict: Outcome,
}

impl Leaf for Notified {
	const PATH: &'static str = "notified";

	fn span_list(&self) -> Vec<Span> {
		let head = [
			Span::text(WORD, WORD_TEXT),
			Span::text(WORD, " "),
			Span::Mark {
				style: self.verdict.style(),
			},
			Span::text(WORD, " "),
		];
		let scope = self.scope.iter().flat_map(|scope| {
			[
				Span::text(SCOPE, visible(scope).into_owned()),
				Span::text(WORD, " "),
			]
		});
		head.into_iter()
			.chain(scope)
			.chain([Span::text(ARGV, self.command.as_str())])
			.collect()
	}
}

#[must_use]
pub fn notified(verdict: Outcome, scope: Option<&str>, command: &str) -> Fragment {
	Fragment::from(Notified {
		command: command.to_owned(),
		scope: scope.map(str::to_owned),
		verdict,
	})
}
