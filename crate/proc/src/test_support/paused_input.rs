use std::io::{self, Write};
use std::path::Path;

use clock::Clock;
use tracing_subscriber::filter::Targets;
#[cfg(feature = "report")]
use ui::ReportConfig;
use ui::{Mode, Stdio, Terminal, TerminalSize};

use super::run_input::{PLAIN, stdio};
use crate::diagnostic::{PreSessionBuffer, default_log_filter};
use crate::runner::Runner;
use crate::session::TerminalInput;
use crate::signal_source::SignalSource;

pub(crate) type EventWriterOpener = dyn Fn(&Path) -> io::Result<Box<dyn Write + Send>>;

pub(super) struct PausedInput<'input> {
	pub clock: Option<&'input dyn Clock>,
	pub event_opener: Option<&'input EventWriterOpener>,
	pub limit: Option<usize>,
	pub log_filter: Targets,
	pub mode: Mode,
	pub on_terminal: bool,
	pub pre_session: PreSessionBuffer,
	#[cfg(feature = "report")]
	pub report: Option<ReportConfig>,
	pub runner: &'input dyn Runner,
	pub signal_source: &'input dyn SignalSource,
	pub size: Option<TerminalSize>,
	pub stdio: Stdio,
	pub terminal_input: Option<TerminalInput>,
}

impl<'input> PausedInput<'input> {
	pub(super) fn plain(
		runner: &'input dyn Runner,
		signal_source: &'input dyn SignalSource,
	) -> Self {
		Self {
			runner,
			signal_source,
			event_opener: None,
			stdio: stdio(Box::new(io::sink())),
			mode: PLAIN,
			on_terminal: false,
			size: None,
			limit: None,
			log_filter: default_log_filter(),
			pre_session: PreSessionBuffer::default(),
			#[cfg(feature = "report")]
			report: None,
			clock: None,
			terminal_input: None,
		}
	}
}

pub(super) const fn sized_terminal(size: Option<TerminalSize>) -> Terminal {
	Terminal {
		is_terminal: true,
		stderr_is_terminal: true,
		size,
	}
}
