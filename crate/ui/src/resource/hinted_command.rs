use serde::{Deserialize, Serialize};

use super::command::Command;
use super::shell_quoted::shell_quoted;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

pub const ARGV: StyleKey = StyleKey::new("hinted_command.argv");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct HintedCommand(pub Command);

impl Leaf for HintedCommand {
	const PATH: &'static str = "hinted_command";

	fn span_list(&self) -> Vec<Span> {
		vec![Span::text(ARGV, shell_quoted(&self.0.argv))]
	}
}

#[must_use]
pub fn hinted_command(argv: &[&str]) -> Fragment {
	Fragment::from(HintedCommand(Command::from(argv)))
}
