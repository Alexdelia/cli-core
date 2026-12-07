use std::fmt::{self, Debug, Formatter};

use clock::Clock;
use tokio::runtime::Runtime;
use tracing_subscriber::filter::Targets;
use ui::{EventLog, TerminalSize};

use super::TerminalInput;
use crate::diagnostic::PreSessionBuffer;
use crate::runner::Runner;
use crate::signal_source::SignalSource;

pub struct SessionSetup<'setup> {
	pub clock: &'setup dyn Clock,
	pub log: EventLog<'setup>,
	pub log_filter: Targets,
	pub on_terminal: bool,
	pub pre_session: PreSessionBuffer,
	pub runner: &'setup dyn Runner,
	pub runtime: &'setup Runtime,
	pub signal_source: &'setup dyn SignalSource,
	pub size: Option<TerminalSize>,
	pub terminal_input: Option<TerminalInput>,
}

impl Debug for SessionSetup<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("SessionSetup")
			.field("on_terminal", &self.on_terminal)
			.field("size", &self.size)
			.finish_non_exhaustive()
	}
}
