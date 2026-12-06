use std::io::Write;

use super::size_handle::SizeHandle;
use crate::console::{Stdio, Terminal};

#[must_use]
pub fn polling_stdio(
	out: Box<dyn Write + Send>,
	err: Box<dyn Write + Send>,
	terminal: Terminal,
	size: SizeHandle,
) -> Stdio {
	Stdio::new(out, err, terminal).with_size_poll(move || size.get())
}
