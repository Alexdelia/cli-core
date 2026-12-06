use super::captured_on::captured_on;
use super::shared_buffer::SharedBuffer;
use crate::console::{Stdio, Terminal};
use crate::event::TerminalSize;

#[derive(Debug)]
pub struct Captured {
	pub err: SharedBuffer,
	pub out: SharedBuffer,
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
