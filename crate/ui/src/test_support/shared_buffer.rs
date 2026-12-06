use std::io::{self, Write};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

#[derive(Debug, Default)]
struct Recorded {
	byte_string: Vec<u8>,
	write_offset_list: Vec<usize>,
}

impl Recorded {
	fn append(&mut self, byte_list: &[u8]) {
		self.write_offset_list.push(self.byte_string.len());
		self.byte_string.extend_from_slice(byte_list);
	}
}

#[derive(Clone, Debug, Default)]
pub struct SharedBuffer(Arc<Mutex<Recorded>>);

impl SharedBuffer {
	#[must_use]
	pub fn byte_string(&self) -> Vec<u8> {
		self.recorded().byte_string.clone()
	}

	fn recorded(&self) -> MutexGuard<'_, Recorded> {
		self.0.lock().unwrap_or_else(PoisonError::into_inner)
	}

	#[must_use]
	pub fn text(&self) -> Option<String> {
		String::from_utf8(self.byte_string()).ok()
	}

	#[must_use]
	pub fn write_offset_list(&self) -> Vec<usize> {
		self.recorded().write_offset_list.clone()
	}
}

impl Write for SharedBuffer {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.recorded().append(buf);
		Ok(buf.len())
	}
}
