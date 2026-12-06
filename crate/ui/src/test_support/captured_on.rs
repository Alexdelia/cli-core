use super::captured::Captured;
use super::shared_buffer::SharedBuffer;
use crate::console::{Stdio, Terminal};

#[must_use]
pub fn captured_on(terminal: Terminal) -> Captured {
	let out = SharedBuffer::default();
	let err = SharedBuffer::default();
	let stdio = Stdio::new(Box::new(out.clone()), Box::new(err.clone()), terminal);
	Captured { err, out, stdio }
}
