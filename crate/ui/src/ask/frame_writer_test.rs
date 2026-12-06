use std::io::{self, Write as _};
use std::os::fd::AsRawFd as _;
use std::sync::Arc;

use super::drawn_frame::DrawnFrame;
use super::frame_writer::FrameWriter;
use crate::test_support::failing_writer::FailingWriter;
use crate::test_support::shared_buffer::SharedBuffer;

fn drawn_after(write_list: &[&str]) -> usize {
	let frame = Arc::new(DrawnFrame::default());
	let out = SharedBuffer::default();
	let mut writer = FrameWriter::new(out.clone(), Arc::clone(&frame));
	for text in write_list {
		writer.write_all(text.as_bytes()).unwrap();
	}
	writer.flush().unwrap();
	assert_eq!(out.byte_string(), write_list.concat().as_bytes());
	frame.row()
}

#[test]
fn each_new_line_is_a_drawn_row() {
	assert_eq!(drawn_after(&["clean [y/N] "]), 0);
	assert_eq!(drawn_after(&["a\nb\n", "c\n"]), 3);
}

#[test]
fn cursor_up_takes_each_row_back() {
	assert_eq!(drawn_after(&["a\nb\nc\n", "\x1b[2A"]), 1);
	assert_eq!(drawn_after(&["a\nb\n", "\x1b[A"]), 1);
	assert_eq!(drawn_after(&["a\n", "\x1b[9A"]), 0);
	assert_eq!(drawn_after(&["a\nb\n\x1b[2A\r\x1b[Jc\n"]), 1);
}

#[test]
fn cursor_down_moves_a_row_forward() {
	assert_eq!(drawn_after(&["a\n", "\x1b[2B"]), 3);
	assert_eq!(drawn_after(&["a\n", "\x1b[B"]), 2);
}

#[test]
fn console_clear_last_line_keeps_the_row_above() {
	let cleared = [
		"a\nb\nc\n",
		"\x1b[2A",
		"\r\x1b[2K",
		"\x1b[1B",
		"\r\x1b[2K",
		"\x1b[1B",
		"\x1b[2A",
	];
	assert_eq!(drawn_after(&cleared), 1);
}

#[test]
fn other_sequence_moves_no_row() {
	assert_eq!(
		drawn_after(&["a\n\x1b[?25l\x1b[2K\x1b[0m\x1b", "\x1b[3"]),
		1
	);
}

#[test]
fn failed_write_moves_no_row() {
	let frame = Arc::new(DrawnFrame::default());
	let mut writer = FrameWriter::new(FailingWriter::after(0), Arc::clone(&frame));
	let error = writer.write(b"a\n").unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::StorageFull);
	assert_eq!(frame.row(), 0);
}

#[test]
fn write_after_abandon_is_dropped() {
	let frame = Arc::new(DrawnFrame::default());
	let out = SharedBuffer::default();
	let mut writer = FrameWriter::new(out.clone(), Arc::clone(&frame));
	writer.write_all(b"query\n").unwrap();
	frame.abandon();
	assert_eq!(writer.write(b"redrawn\n").unwrap(), 8);
	writer.flush().unwrap();
	assert_eq!(out.byte_string(), b"query\n");
	assert_eq!(frame.row(), 1);
}

#[test]
fn raw_fd_is_the_wrapped_one() {
	let (reader, out) = io::pipe().unwrap();
	let raw = out.as_raw_fd();
	let writer = FrameWriter::new(out, Arc::default());
	assert_eq!(writer.as_raw_fd(), raw);
	drop(reader);
}
