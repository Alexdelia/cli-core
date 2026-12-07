use std::io::{self, Write};

#[derive(Default)]
pub(crate) struct PanickingWriter {
	panicked: bool,
}

impl Write for PanickingWriter {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		if !self.panicked {
			self.panicked = true;
			explode();
		}
		Ok(buf.len())
	}
}

fn explode() -> ! {
	panic!("writer panicked");
}
