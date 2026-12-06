use serde::{Deserialize, Serialize};

use super::run_scope::RunScope;
use super::schema::readable_schema;
use super::terminal_size::TerminalSize;
use crate::resource::Label;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunHeader {
	pub argv: Vec<String>,
	pub cwd: String,
	pub pid: u32,
	pub process: Label,
	#[serde(deserialize_with = "readable_schema")]
	pub schema: u32,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub scope: Option<RunScope>,
	pub size: Option<TerminalSize>,
	pub version: String,
}
