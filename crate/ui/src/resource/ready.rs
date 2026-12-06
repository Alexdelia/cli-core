use serde::{Deserialize, Serialize};

use super::label::{Label, NAME};
use super::separator::SYMBOL;
use crate::fragment::Fragment;
use crate::leaf::Leaf;
use crate::span::Span;
use crate::style_key::StyleKey;

const WORD_TEXT: &str = "ready";

pub const PORT: StyleKey = StyleKey::new("ready.port");
pub const ROLE: StyleKey = StyleKey::new("ready.role");
pub const WORD: StyleKey = StyleKey::new("ready.word");

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ready {
	pub port_list: Vec<RolePort>,
	pub process: Label,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RolePort {
	pub port: u16,
	pub role: Label,
}

impl Leaf for Ready {
	const PATH: &'static str = "ready";

	fn span_list(&self) -> Vec<Span> {
		let head = [
			Span::text(WORD, WORD_TEXT),
			Span::text(WORD, " "),
			Span::text(NAME, self.process.as_str()),
		];
		let port_list = self.port_list.iter().flat_map(|role_port| {
			[
				Span::text(WORD, " "),
				Span::text(ROLE, role_port.role.as_str()),
				Span::text(SYMBOL, ":"),
				Span::text(PORT, role_port.port.to_string()),
			]
		});
		head.into_iter().chain(port_list).collect()
	}
}

#[must_use]
pub fn ready(process: Label, port_list: &[(Label, u16)]) -> Fragment {
	Fragment::from(Ready {
		port_list: port_list
			.iter()
			.map(|role_port| RolePort {
				port: role_port.1,
				role: role_port.0.clone(),
			})
			.collect(),
		process,
	})
}
