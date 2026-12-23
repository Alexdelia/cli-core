#![cfg(feature = "report")]

use std::io::{self, Write};
use std::sync::{Arc, Condvar, Mutex};

#[derive(Clone, Default)]
pub(crate) struct AwaitedScreen(Arc<ScreenState>);

#[derive(Default)]
struct ScreenState {
	drawn: Condvar,
	text: Mutex<String>,
}

impl AwaitedScreen {
	fn draw(&self, byte_list: &[u8]) {
		self.0
			.text
			.lock()
			.unwrap()
			.push_str(&String::from_utf8_lossy(byte_list));
		self.0.drawn.notify_all();
	}

	pub(crate) fn wait_for(&self, fragment: &str) {
		let _text = self
			.0
			.drawn
			.wait_while(self.0.text.lock().unwrap(), |text| !text.contains(fragment))
			.unwrap();
	}
}

impl Write for AwaitedScreen {
	fn flush(&mut self) -> io::Result<()> {
		Ok(())
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		self.draw(buf);
		Ok(buf.len())
	}
}
