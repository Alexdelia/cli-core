use std::fmt::{self, Debug, Formatter};

use ui::{ChildLine, Stream};

use crate::runner::ChildChunk;
use crate::signal_source::Interrupt;

#[derive(Clone, Copy)]
pub struct RunHook<'hook> {
	pub accepted: &'hook dyn Fn(Interrupt) -> bool,
	pub line: &'hook dyn Fn(&ChildLine),
	pub planned_stop: &'hook dyn Fn() -> bool,
	pub spawned: &'hook dyn Fn(u32),
	pub stderr_line: &'hook dyn Fn(&ChildLine),
}

impl Debug for RunHook<'_> {
	fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
		f.debug_struct("RunHook").finish_non_exhaustive()
	}
}

impl Default for RunHook<'_> {
	fn default() -> Self {
		Self {
			spawned: &unreported,
			accepted: &refused,
			line: &ignored,
			planned_stop: &unplanned,
			stderr_line: &ignored,
		}
	}
}

impl<'hook> RunHook<'hook> {
	pub(super) fn chunk_read(&self, chunk: &ChildChunk) {
		chunk
			.line_list
			.iter()
			.for_each(self.line_read(chunk.stream));
	}

	pub(super) const fn line_read(&self, stream: Stream) -> &'hook dyn Fn(&ChildLine) {
		match stream {
			Stream::Stdout => self.line,
			Stream::Stderr => self.stderr_line,
		}
	}
}

const fn unreported(_pid: u32) {}

const fn refused(_interrupt: Interrupt) -> bool {
	false
}

const fn ignored(_line: &ChildLine) {}

const fn unplanned() -> bool {
	false
}
