use serde::{Deserialize, Serialize};

use super::outcome::{KO, OK};
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

const BAR_TEXT: &str = "|";
const BETWEEN: &str = "/";
const CLOSE: &str = "]";
const NO: &str = "N";
const OPEN: &str = "[";
const YES: &str = "y";

pub const BAR: StyleKey = StyleKey::new("prompt.bar");
pub const BRACKET: StyleKey = StyleKey::new("prompt.bracket");
pub const CARET: StyleKey = StyleKey::new("prompt.caret");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Prompt {
	Caret(char),
	CaretBar,
	ConfirmKey,
}

impl Leaf for Prompt {
	const PATH: &'static str = "prompt";

	fn span_list(&self) -> Vec<Span> {
		match *self {
			Self::Caret(under) => vec![Span::text(CARET, under.to_string())],
			Self::CaretBar => vec![Span::text(BAR, BAR_TEXT)],
			Self::ConfirmKey => vec![
				Span::text(BRACKET, OPEN),
				Span::text(OK, YES),
				Span::text(BRACKET, BETWEEN),
				Span::text(KO, NO),
				Span::text(BRACKET, CLOSE),
			],
		}
	}
}

#[must_use]
pub fn confirm_key() -> Fragment {
	Fragment::from(Prompt::ConfirmKey)
}

#[must_use]
pub fn caret(under: char) -> Fragment {
	Fragment::from(Prompt::Caret(under))
}

#[must_use]
pub fn caret_bar() -> Fragment {
	Fragment::from(Prompt::CaretBar)
}
