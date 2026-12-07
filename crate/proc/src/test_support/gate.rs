use std::io::{self, Write};

use ui::test_support::shared_buffer::SharedBuffer;

use super::flag::Flag;

#[derive(Clone, Default)]
pub(crate) struct Gate {
	entered: Flag,
	held_fragment: &'static [u8],
	open: Flag,
	written: SharedBuffer,
}

impl Gate {
	pub(crate) fn holding(held_fragment: &'static [u8]) -> Self {
		Self {
			held_fragment,
			..Self::default()
		}
	}

	pub(crate) fn open(&self) {
		self.open.raise();
	}

	pub(crate) fn text(&self) -> String {
		self.written.text().unwrap()
	}

	pub(crate) fn wait_entered(&self) {
		self.entered.wait();
	}

	pub(crate) fn write_offset_list(&self) -> Vec<usize> {
		self.written.write_offset_list()
	}
}

impl Write for Gate {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if holds(buf, self.held_fragment) {
			self.entered.raise();
			self.open.wait();
		}
		self.written.write(buf)
	}
}

fn holds(buf: &[u8], fragment: &[u8]) -> bool {
	fragment.is_empty() || buf.windows(fragment.len()).any(|window| window == fragment)
}
