use serde::{Deserialize, Serialize};

use super::shell_quoted::shell_quoted;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const ARGV: StyleKey = StyleKey::new("command.argv");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Command {
	pub argv: Vec<String>,
}

impl From<&[&str]> for Command {
	fn from(argv: &[&str]) -> Self {
		Self {
			argv: argv.iter().map(|argument| (*argument).to_owned()).collect(),
		}
	}
}

impl Leaf for Command {
	const PATH: &'static str = "command";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(ARGV, shell_quoted(&self.argv))]
	}
}

#[must_use]
pub fn command(argv: &[&str]) -> Fragment {
	Fragment::from(Command::from(argv))
}
