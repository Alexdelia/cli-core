use std::io;
use std::mem;
use std::path::{Path, PathBuf};

use super::console_state::ConsoleState;
use super::log_file_map::LogFileMap;
use crate::console::Stdio;
use crate::event::{Stream, TaskId, TerminalSize};
use crate::projection::{RunState, Sink};
use crate::run_file_name::RUN_LOG;
use crate::terminal_escape::{AUTOWRAP_ON, CURSOR_SHOWN, LINE_END};

pub(super) const HELD_CONSOLE_LIMIT: usize = 10_000;

pub(super) struct SinkWriter<'stdio> {
	console: ConsoleState,
	dropped_line_count: usize,
	held_console: Option<Vec<(Stream, String)>>,
	log_file_map: LogFileMap,
	open_line: bool,
	run_log: PathBuf,
	stdio: &'stdio mut Stdio,
	#[cfg(feature = "report")]
	survives_closed_pipe: bool,
}

impl<'stdio> SinkWriter<'stdio> {
	fn attempt<O>(&mut self, operation: O) -> io::Result<()>
	where
		O: FnOnce(&mut Self) -> io::Result<()>,
	{
		if !self.console.is_open() {
			return Ok(());
		}
		let result = operation(self).inspect_err(|_failure| self.console = ConsoleState::Failed);
		#[cfg(feature = "report")]
		if self.survives_closed_pipe && is_closed_pipe(&result) {
			return Ok(());
		}
		result
	}

	pub(super) fn can_ask(&self) -> bool {
		self.console.takes_prompt() && self.stdio.can_ask()
	}

	pub(super) fn draw(&mut self, byte_list: &[u8]) -> io::Result<()> {
		self.open_line = byte_list
			.last()
			.map_or(self.open_line, |last| *last != b'\n');
		self.attempt(|writer| writer.stdio.write_raw(byte_list))
	}

	pub(super) fn flush(&mut self) -> io::Result<()> {
		self.log_file_map.flush();
		self.attempt(|writer| writer.stdio.flush())
	}

	pub(super) fn flush_log(&mut self, sink: Sink) {
		self.log_file_map.flush_log(sink);
	}

	pub(super) fn has_lost(&self, sink: Sink) -> bool {
		self.log_file_map.is_lost(sink)
	}

	pub(super) fn hold_console(&mut self) {
		let _held = self.held_console.get_or_insert_with(Vec::new);
	}

	pub(super) fn lost_task_list(&self) -> Vec<TaskId> {
		self.log_file_map.lost_task_list()
	}

	pub(super) fn new(stdio: &'stdio mut Stdio, run_dir: &Path) -> Self {
		Self {
			console: ConsoleState::Open,
			dropped_line_count: 0,
			held_console: None,
			log_file_map: LogFileMap::default(),
			open_line: false,
			run_log: run_dir.join(RUN_LOG),
			stdio,
			#[cfg(feature = "report")]
			survives_closed_pipe: false,
		}
	}

	pub(super) fn release_console(&mut self) -> io::Result<()> {
		let held = self.held_console.take().unwrap_or_default();
		self.attempt(|writer| {
			for (stream, text) in held {
				writer.write_console(stream, &text);
			}
			Ok(())
		})
	}

	pub(super) fn restore_terminal(&mut self) -> io::Result<()> {
		if !self.stdio.terminal().is_terminal {
			return Ok(());
		}
		let restore = [AUTOWRAP_ON, CURSOR_SHOWN].concat();
		self.attempt(|writer| writer.stdio.write_raw(restore.as_bytes()))
	}

	#[cfg(feature = "report")]
	pub(super) fn silenced(self) -> Self {
		Self {
			console: ConsoleState::Silent,
			..self
		}
	}

	pub(super) fn size(&self) -> Option<TerminalSize> {
		self.stdio.size()
	}

	pub(super) const fn stdio(&mut self) -> &mut Stdio {
		self.stdio
	}

	#[cfg(feature = "report")]
	pub(super) fn surviving_closed_pipe(self) -> Self {
		Self {
			survives_closed_pipe: true,
			..self
		}
	}

	pub(super) const fn take_dropped_line_count(&mut self) -> usize {
		mem::replace(&mut self.dropped_line_count, 0)
	}

	pub(super) const fn take_file_failure(&mut self) -> Option<io::Error> {
		self.log_file_map.take_failure()
	}

	pub(super) fn write(&mut self, sink: Sink, text: &str, state: &RunState) -> io::Result<()> {
		match sink {
			Sink::RunLog => self.log_file_map.append(sink, &self.run_log, text),
			Sink::Stderr => return self.write_stream(Stream::Stderr, text),
			Sink::Stdout => return self.write_stream(Stream::Stdout, text),
			Sink::TaskLog(id) => {
				if let Some(path) = state.log_path(id) {
					self.log_file_map.append(sink, path, text);
				}
			}
		}
		Ok(())
	}

	fn write_console(&mut self, stream: Stream, text: &str) {
		if let Some(held) = self.held_console.as_mut() {
			if held.len() < HELD_CONSOLE_LIMIT {
				held.push((stream, text.to_owned()));
			} else {
				let dropped = text.lines().count().max(1);
				self.dropped_line_count = self.dropped_line_count.saturating_add(dropped);
			}
			return;
		}
		if stream == Stream::Stdout && mem::take(&mut self.open_line) {
			self.stdio.write_unflushed(stream, LINE_END);
		}
		self.stdio.write_unflushed(stream, text);
	}

	fn write_stream(&mut self, stream: Stream, text: &str) -> io::Result<()> {
		self.attempt(|writer| {
			writer.write_console(stream, text);
			Ok(())
		})
	}
}

#[cfg(feature = "report")]
fn is_closed_pipe(result: &io::Result<()>) -> bool {
	result
		.as_ref()
		.is_err_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
}
