#[cfg(not(feature = "report"))]
use serde::Deserializer;
#[cfg(not(feature = "report"))]
use serde::de::Error as DeError;
use serde::{Deserialize, Serialize};

use super::run_scope::RunScope;
use super::schema::readable_schema;
use super::terminal_size::TerminalSize;
use crate::resource::Label;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "report", derive(Deserialize))]
pub struct RunHeader {
	pub argv: Vec<String>,
	pub cwd: String,
	pub pid: u32,
	pub process: Label,
	#[cfg(feature = "report")]
	#[serde(default, skip_serializing_if = "std::ops::Not::not")]
	pub report_mode: bool,
	#[serde(deserialize_with = "readable_schema")]
	pub schema: u32,
	#[serde(default, skip_serializing_if = "Option::is_none")]
	pub scope: Option<RunScope>,
	pub size: Option<TerminalSize>,
	pub version: String,
}

#[cfg(not(feature = "report"))]
impl<'de> Deserialize<'de> for RunHeader {
	fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
	where
		D: Deserializer<'de>,
	{
		#[derive(Deserialize)]
		struct Wire {
			argv: Vec<String>,
			cwd: String,
			pid: u32,
			process: Label,
			#[serde(default)]
			report_mode: bool,
			#[serde(deserialize_with = "readable_schema")]
			schema: u32,
			#[serde(default)]
			scope: Option<RunScope>,
			size: Option<TerminalSize>,
			version: String,
		}
		let wire = Wire::deserialize(deserializer)?;
		if wire.report_mode {
			return Err(<D::Error as DeError>::custom(
				"report logs require the report feature",
			));
		}
		Ok(Self {
			argv: wire.argv,
			cwd: wire.cwd,
			pid: wire.pid,
			process: wire.process,
			schema: wire.schema,
			scope: wire.scope,
			size: wire.size,
			version: wire.version,
		})
	}
}
