use crate::event::{RunHeader, RunScope, SCHEMA, TerminalSize};
use crate::resource::Label;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunHeaderInput {
	pub argv: Vec<String>,
	pub cwd: String,
	pub pid: u32,
	pub process: Label,
	#[cfg(feature = "report")]
	pub report_mode: bool,
	pub scope: Option<RunScope>,
	pub version: String,
}

impl RunHeaderInput {
	pub(crate) fn into_header(self, size: Option<TerminalSize>) -> RunHeader {
		RunHeader {
			argv: self.argv,
			cwd: self.cwd,
			pid: self.pid,
			process: self.process,
			#[cfg(feature = "report")]
			report_mode: self.report_mode,
			schema: SCHEMA,
			scope: self.scope,
			size,
			version: self.version,
		}
	}
}
