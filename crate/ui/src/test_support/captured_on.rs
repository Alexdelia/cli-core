use super::captured::Captured;
use super::captured_polling::captured_polling;
use super::size_handle::SizeHandle;
use crate::console::Terminal;

#[must_use]
pub fn captured_on(terminal: Terminal) -> Captured {
	captured_polling(terminal, SizeHandle::new(terminal.size))
}
