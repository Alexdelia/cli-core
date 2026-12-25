use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Write as _};
use std::mem;
use std::path::{Path, PathBuf};

use super::buffer_capacity::BUFFER_CAPACITY;
use super::console_state::ConsoleState;
use crate::console::Stdio;
use crate::event::{Stream, TerminalSize};
use crate::projection::{RunState, Sink};
use crate::run_file_name::RUN_LOG;
use crate::terminal_escape::{AUTOWRAP_ON, CURSOR_SHOWN, LINE_END};

pub(super) const HELD_CONSOLE_LIMIT: usize = 10_000;

pub(super) struct SinkWriter<'stdio> {
	console: ConsoleState,
	dropped_line_count: usize,
	failed_file_list: HashSet<Sink>,
	file_map: HashMap<Sink, BufWriter<File>>,
	held_console: Option<Vec<(Stream, String)>>,
	open_line: bool,
	run_log: PathBuf,
	stdio: &'stdio mut Stdio,
	#[cfg(feature = "report")]
	survives_closed_pipe: bool,
}

impl<'stdio> SinkWriter<'stdio> {
	fn attempt<O>(&mut self, sink: Sink, operation: O) -> io::Result<()>
	where
		O: FnOnce(&mut Self) -> io::Result<()>,
	{
		if self.is_skipped(sink) {
			return Ok(());
		}
		let result = operation(self).inspect_err(|_failure| self.mark_failed(sink));
		#[cfg(feature = "report")]
		if self.survives_closed_pipe && sink.console_stream().is_some() && is_closed_pipe(&result) {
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
		self.attempt(Sink::Stdout, |writer| writer.stdio.write_raw(byte_list))
	}

	pub(super) fn flush(&mut self) -> io::Result<()> {
		let file_sink_list: Vec<Sink> = self.file_map.keys().copied().collect();
		let mut result = self.flush_sink(Sink::Stdout);
		for sink in file_sink_list {
			let flushed = self.flush_sink(sink);
			result = result.and(flushed);
		}
		result
	}

	fn flush_sink(&mut self, sink: Sink) -> io::Result<()> {
		self.attempt(sink, |writer| writer.flush_through(sink))
	}

	fn flush_through(&mut self, sink: Sink) -> io::Result<()> {
		match sink {
			Sink::RunLog | Sink::TaskLog(_) => self
				.file_map
				.get_mut(&sink)
				.map_or(Ok(()), BufWriter::flush),
			Sink::Stderr | Sink::Stdout => self.stdio.flush(),
		}
	}

	pub(super) fn hold_console(&mut self) {
		let _held = self.held_console.get_or_insert_with(Vec::new);
	}

	fn is_skipped(&self, sink: Sink) -> bool {
		if sink.console_stream().is_some() {
			!self.console.is_open()
		} else {
			self.failed_file_list.contains(&sink)
		}
	}

	fn mark_failed(&mut self, sink: Sink) {
		if sink.console_stream().is_some() {
			self.console = ConsoleState::Failed;
		} else {
			let _first_failure = self.failed_file_list.insert(sink);
		}
	}

	pub(super) fn new(stdio: &'stdio mut Stdio, run_dir: &Path) -> Self {
		Self {
			console: ConsoleState::Open,
			dropped_line_count: 0,
			failed_file_list: HashSet::new(),
			file_map: HashMap::new(),
			held_console: None,
			open_line: false,
			run_log: run_dir.join(RUN_LOG),
			stdio,
			#[cfg(feature = "report")]
			survives_closed_pipe: false,
		}
	}

	pub(super) fn release_console(&mut self) -> io::Result<()> {
		let held = self.held_console.take().unwrap_or_default();
		self.attempt(Sink::Stdout, |writer| {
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
		self.attempt(Sink::Stdout, |writer| {
			writer.stdio.write_raw(restore.as_bytes())
		})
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

	pub(super) fn write(&mut self, sink: Sink, text: &str, state: &RunState) -> io::Result<()> {
		self.attempt(sink, |writer| writer.write_through(sink, text, state))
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

	fn write_through(&mut self, sink: Sink, text: &str, state: &RunState) -> io::Result<()> {
		match sink {
			Sink::RunLog => append_to(&mut self.file_map, sink, &self.run_log, text),
			Sink::Stderr => {
				self.write_console(Stream::Stderr, text);
				Ok(())
			}
			Sink::Stdout => {
				self.write_console(Stream::Stdout, text);
				Ok(())
			}
			Sink::TaskLog(id) => state.log_path(id).map_or(Ok(()), |path| {
				append_to(&mut self.file_map, sink, path, text)
			}),
		}
	}
}

fn append_to(
	file_map: &mut HashMap<Sink, BufWriter<File>>,
	sink: Sink,
	path: &Path,
	text: &str,
) -> io::Result<()> {
	let file = match file_map.entry(sink) {
		Entry::Occupied(entry) => entry.into_mut(),
		Entry::Vacant(entry) => {
			let file = OpenOptions::new().create(true).append(true).open(path)?;
			entry.insert(BufWriter::with_capacity(BUFFER_CAPACITY, file))
		}
	};
	file.write_all(text.as_bytes())
}

#[cfg(feature = "report")]
fn is_closed_pipe(result: &io::Result<()>) -> bool {
	result
		.as_ref()
		.is_err_and(|error| error.kind() == io::ErrorKind::BrokenPipe)
}
