use super::captured::Captured;
use super::polling_stdio::polling_stdio;
use super::shared_buffer::SharedBuffer;
use super::size_handle::SizeHandle;
use crate::console::Terminal;

#[must_use]
pub fn captured_polling(terminal: Terminal, size: SizeHandle) -> Captured {
	let out = SharedBuffer::default();
	let err = SharedBuffer::default();
	let stdio = polling_stdio(
		Box::new(out.clone()),
		Box::new(err.clone()),
		terminal,
		size.clone(),
	);
	Captured {
		err,
		out,
		size,
		stdio,
	}
}
