use std::io::{self, Write};
use std::os::fd::{AsRawFd, RawFd};
use std::sync::Arc;

use super::drawn_frame::DrawnFrame;

const CONTROL_SEQUENCE: &[u8] = b"[";
const CURSOR_DOWN: u8 = b'B';
const CURSOR_UP: u8 = b'A';
const ESCAPE: u8 = 0x1b;
const NEW_LINE: u8 = b'\n';

#[derive(Debug)]
pub(crate) struct FrameWriter<W> {
	frame: Arc<DrawnFrame>,
	out: W,
}

impl<W> FrameWriter<W> {
	pub(crate) const fn new(out: W, frame: Arc<DrawnFrame>) -> Self {
		Self { frame, out }
	}
}

impl<W: AsRawFd> AsRawFd for FrameWriter<W> {
	fn as_raw_fd(&self) -> RawFd {
		self.out.as_raw_fd()
	}
}

impl<W: Write> Write for FrameWriter<W> {
	fn flush(&mut self) -> io::Result<()> {
		self.out.flush()
	}

	fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
		let drawn = if self.frame.is_abandoned() {
			Ok(())
		} else {
			self.out.write_all(buf).map(|()| {
				self.frame.set_row(moved_row(self.frame.row(), buf));
			})
		};
		drawn.map(|()| buf.len())
	}
}

fn moved_row(drawn: usize, byte_list: &[u8]) -> usize {
	let mut segment_list = byte_list.split(|&byte| byte == ESCAPE);
	let lead = segment_list.next().map_or(0, new_line_count);
	segment_list.fold(drawn.saturating_add(lead), |row, segment| {
		cursor_moved(row, segment).saturating_add(new_line_count(segment))
	})
}

fn new_line_count(segment: &[u8]) -> usize {
	segment
		.iter()
		.map(|&byte| usize::from(byte == NEW_LINE))
		.sum()
}

fn cursor_moved(row: usize, segment: &[u8]) -> usize {
	match cursor_move(segment) {
		Some((CURSOR_DOWN, count)) => row.saturating_add(count),
		Some((CURSOR_UP, count)) => row.saturating_sub(count),
		_ => row,
	}
}

fn cursor_move(segment: &[u8]) -> Option<(u8, usize)> {
	let body = segment.strip_prefix(CONTROL_SEQUENCE)?;
	let digit_count = body.iter().take_while(|byte| byte.is_ascii_digit()).count();
	let (digit_list, rest) = body.split_at(digit_count);
	let final_byte = *rest.first()?;
	let count = str::from_utf8(digit_list)
		.ok()
		.and_then(|digit_text| digit_text.parse().ok())
		.unwrap_or(1);
	Some((final_byte, count))
}
