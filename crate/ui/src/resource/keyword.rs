use serde::{Deserialize, Serialize};

use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const DEBUG: StyleKey = StyleKey::new("keyword.debug");
pub const ERROR: StyleKey = StyleKey::new("keyword.error");
pub const HELP: StyleKey = StyleKey::new("keyword.help");
pub const INFO: StyleKey = StyleKey::new("keyword.info");
pub const WARNING: StyleKey = StyleKey::new("keyword.warning");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keyword {
	Debug,
	Error,
	Help,
	Info,
	Warning,
}

impl Keyword {
	const fn style(self) -> StyleKey {
		match self {
			Self::Debug => DEBUG,
			Self::Error => ERROR,
			Self::Help => HELP,
			Self::Info => INFO,
			Self::Warning => WARNING,
		}
	}

	const fn word(self) -> &'static str {
		match self {
			Self::Debug => "debug",
			Self::Error => "error",
			Self::Help => "help",
			Self::Info => "info",
			Self::Warning => "warning",
		}
	}
}

impl Leaf for Keyword {
	const PATH: &'static str = "keyword";

	fn span_list(&self) -> Vec<Span> {
		vec![
			Span::Prefix {
				style: self.style(),
			},
			Span::text(self.style(), self.word()),
		]
	}
}

#[must_use]
pub fn error() -> Fragment {
	Fragment::from(Keyword::Error)
}

#[must_use]
pub fn warning() -> Fragment {
	Fragment::from(Keyword::Warning)
}

#[must_use]
pub fn help() -> Fragment {
	Fragment::from(Keyword::Help)
}

#[must_use]
pub fn info() -> Fragment {
	Fragment::from(Keyword::Info)
}

#[must_use]
pub fn debug() -> Fragment {
	Fragment::from(Keyword::Debug)
}
