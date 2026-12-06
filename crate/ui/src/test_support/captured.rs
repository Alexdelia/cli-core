use super::captured_on::captured_on;
use super::failing_writer::FailingWriter;
use super::shared_buffer::SharedBuffer;
use super::size_handle::SizeHandle;
use crate::console::{Stdio, Terminal};
use crate::event::TerminalSize;

#[derive(Debug)]
pub struct Captured {
	pub err: SharedBuffer,
	pub out: SharedBuffer,
	pub size: SizeHandle,
	pub stdio: Stdio,
}

#[must_use]
pub fn captured(size: Option<(u16, u16)>) -> Captured {
	let initial = size.map(|(row_count, col_count)| TerminalSize {
		cols: col_count,
		rows: row_count,
	});
	captured_on(Terminal {
		is_terminal: initial.is_some(),
		size: initial,
		stderr_is_terminal: initial.is_some(),
	})
}

#[must_use]
pub fn closed_stdout() -> (Stdio, SharedBuffer) {
	let err = SharedBuffer::default();
	let stdio = Stdio::new(
		Box::new(FailingWriter::after(0)),
		Box::new(err.clone()),
		Terminal::default(),
	);
	(stdio, err)
}
