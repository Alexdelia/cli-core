use std::fmt::{self, Debug, Formatter};
use std::io::{self, IsTerminal as _, Write};
use std::mem;

use super::{MachineOutput, Terminal, UiEnv};
use crate::ask::{AskError, Prompter, terminal_prompter};
use crate::event::{Stream, TerminalSize};

pub struct Stdio {
	err: Box<dyn Write + Send>,
	out: Box<dyn Write + Send>,
	pending: Vec<(Stream, String)>,
	prompter: Option<Box<dyn Prompter>>,
	stdout_on_stderr: bool,
	terminal: Terminal,
}

impl Stdio {
	#[must_use]
	pub fn can_ask(&self) -> bool {
		self.prompter.is_some()
	}

	pub(crate) fn flush(&mut self) -> io::Result<()> {
		let result = mem::take(&mut self.pending)
			.into_iter()
			.try_for_each(|(stream, text)| self.writer(stream).write_all(text.as_bytes()));
		let out = self.out.flush();
		let err = self.err.flush();
		result.and(out).and(err)
	}

	pub const fn machine(&mut self) -> MachineOutput<'_> {
		MachineOutput::new(self)
	}

	#[must_use]
	pub fn new(out: Box<dyn Write + Send>, err: Box<dyn Write + Send>, terminal: Terminal) -> Self {
		Self {
			err,
			out,
			pending: Vec::new(),
			prompter: None,
			stdout_on_stderr: false,
			terminal,
		}
	}

	#[must_use]
	pub fn process(env: &UiEnv) -> Self {
		let terminal = Terminal {
			is_terminal: io::stdout().is_terminal(),
			size: measure(),
			stderr_is_terminal: io::stderr().is_terminal(),
		};
		Self {
			prompter: terminal_prompter(
				io::stdin().is_terminal(),
				terminal.stderr_is_terminal,
				env.claude_code,
			),
			..Self::new(Box::new(io::stdout()), Box::new(io::stderr()), terminal)
		}
	}

	pub(crate) fn prompter(&mut self) -> Result<&mut (dyn Prompter + 'static), AskError> {
		self.flush().map_err(AskError::Io)?;
		self.prompter.as_deref_mut().ok_or(AskError::NoTerminal)
	}

	pub fn set_stdout_on_stderr(&mut self, on: bool) {
		let _unreported = self.flush();
		self.stdout_on_stderr = on;
	}

	#[must_use]
	pub const fn terminal(&self) -> &Terminal {
		&self.terminal
	}

	#[must_use]
	pub fn with_prompter(self, prompter: Box<dyn Prompter>) -> Self {
		Self {
			prompter: Some(prompter),
			..self
		}
	}

	pub(crate) fn write(&mut self, stream: Stream, text: &str) -> io::Result<()> {
		self.write_unflushed(stream, text);
		self.flush()
	}

	pub(crate) fn write_unflushed(&mut self, stream: Stream, text: &str) {
		let same_stream = self.pending.last_mut().filter(|last| last.0 == stream);
		match same_stream {
			Some(last) => last.1.push_str(text),
			None => self.pending.push((stream, text.to_owned())),
		}
	}

	fn writer(&mut self, stream: Stream) -> &mut Box<dyn Write + Send> {
		match stream {
			Stream::Stdout if !self.stdout_on_stderr => &mut self.out,
			Stream::Stderr | Stream::Stdout => &mut self.err,
		}
	}
}

impl Debug for Stdio {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("Stdio")
			.field("terminal", &self.terminal)
			.finish_non_exhaustive()
	}
}

fn measure() -> Option<TerminalSize> {
	::console::Term::stdout().size_checked().map(measured_size)
}

pub(super) const fn measured_size((row_count, col_count): (u16, u16)) -> TerminalSize {
	TerminalSize {
		cols: col_count,
		rows: row_count,
	}
}
