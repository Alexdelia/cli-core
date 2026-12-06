use std::io::Write;
use std::os::fd::AsFd;
use std::sync::Arc;

use super::drawn_frame::DrawnFrame;
use super::saved_termios::SavedTermios;
use crate::terminal_escape::{AUTOWRAP_ON, CURSOR_SHOWN};

const ERASE_BELOW: &str = "\r\x1b[J";

pub(crate) struct TerminalGuard<'saved, F: AsFd, W: Write> {
	frame: Arc<DrawnFrame>,
	out: W,
	saved: &'saved SavedTermios<F>,
}

impl<'saved, F: AsFd, W: Write> TerminalGuard<'saved, F, W> {
	pub(crate) const fn new(
		saved: &'saved SavedTermios<F>,
		frame: Arc<DrawnFrame>,
		out: W,
	) -> Self {
		Self { frame, out, saved }
	}
}

impl<F: AsFd, W: Write> Drop for TerminalGuard<'_, F, W> {
	fn drop(&mut self) {
		self.frame.abandon();
		self.saved.restore();
		let restore = restoring(self.frame.row());
		let _unwritable = self
			.out
			.write_all(restore.as_bytes())
			.and_then(|()| self.out.flush());
	}
}

fn restoring(drawn_row: usize) -> String {
	let back_to_frame_top = match drawn_row {
		0 => String::new(),
		row => format!("\x1b[{row}A"),
	};
	format!("{back_to_frame_top}{ERASE_BELOW}{AUTOWRAP_ON}{CURSOR_SHOWN}")
}
