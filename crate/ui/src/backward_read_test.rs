use std::io::{self, Read, Seek, SeekFrom};

use super::backward_read::{BackwardRead, backward_byte_list, backward_find};
use crate::test_support::counting_reader::CountingReader;

struct Unreadable {
	seekable: bool,
}

impl Read for Unreadable {
	fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
		Err(io::Error::from(io::ErrorKind::PermissionDenied))
	}
}

impl Seek for Unreadable {
	fn seek(&mut self, _pos: SeekFrom) -> io::Result<u64> {
		if self.seekable {
			Ok(8)
		} else {
			Err(io::Error::from(io::ErrorKind::PermissionDenied))
		}
	}
}

#[test]
fn find_reports_a_failed_seek_or_read() {
	for seekable in [false, true] {
		let mut reader = Unreadable { seekable };
		let error = backward_find(&mut reader, 4, 1000, &long_line).unwrap_err();
		assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
	}
}

fn long_line(text: &str) -> Option<usize> {
	text.starts_with('z').then_some(text.len())
}

#[test]
fn find_picks_the_last_whole_line_across_a_block_boundary() {
	let text = format!("zfirst\n{}\nplain\n", "z".repeat(50));
	let mut reader = CountingReader::new(text.into_bytes());
	assert_eq!(
		backward_find(&mut reader, 8, 1000, &long_line).unwrap(),
		Some(50)
	);
}

#[test]
fn find_reaches_the_first_line_and_a_line_without_final_newline() {
	let mut reader = CountingReader::new(b"zab\nplain\nother".to_vec());
	assert_eq!(
		backward_find(&mut reader, 4, 1000, &long_line).unwrap(),
		Some(3)
	);
	let mut last_reader = CountingReader::new(b"plain\nzlast".to_vec());
	assert_eq!(
		backward_find(&mut last_reader, 4, 1000, &long_line).unwrap(),
		Some(5)
	);
}

#[test]
fn find_without_match_is_none() {
	let mut reader = CountingReader::new(b"a\nb\n".to_vec());
	assert_eq!(
		backward_find(&mut reader, 2, 1000, &long_line).unwrap(),
		None
	);
	let mut empty_reader = CountingReader::new(Vec::new());
	assert_eq!(
		backward_find(&mut empty_reader, 2, 1000, &long_line).unwrap(),
		None
	);
}

#[test]
fn find_never_reads_past_the_byte_limit_nor_picks_a_cut_line() {
	let text = format!("zshort\n{}\n", "z".repeat(100));
	let mut reader = CountingReader::new(text.into_bytes());
	assert_eq!(backward_find(&mut reader, 8, 24, &long_line).unwrap(), None);
	assert_eq!(reader.read_byte_count(), 24);
}

const fn backward(block_size: u64, byte_limit: usize) -> BackwardRead {
	BackwardRead::new(1, block_size, byte_limit)
}

#[test]
fn last_line_longer_than_a_block_is_read_back_across_a_block_boundary() {
	let last = "z".repeat(50);
	let text = format!("first\n{last}\n");
	let mut reader = CountingReader::new(text.into_bytes());
	let byte_list = backward_byte_list(&mut reader, &backward(8, 1000)).unwrap();
	let tail = String::from_utf8(byte_list).unwrap();
	assert!(tail.ends_with(&format!("\n{last}\n")), "{tail:?}");
	assert!(reader.read_byte_count() > 8);
}

#[test]
fn byte_limit_cuts_the_last_line() {
	let last = "z".repeat(100);
	let mut reader = CountingReader::new(format!("first\n{last}\n").into_bytes());
	let byte_list = backward_byte_list(&mut reader, &backward(8, 24)).unwrap();
	assert_eq!(byte_list.len(), 24);
	assert!(!byte_list.contains(&b'f'));
}

#[test]
fn byte_list_reports_a_failed_read() {
	let mut reader = Unreadable { seekable: true };
	let error = backward_byte_list(&mut reader, &backward(4, 1000)).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}

#[test]
fn byte_list_reports_a_failed_seek() {
	let mut reader = Unreadable { seekable: false };
	let error = backward_byte_list(&mut reader, &backward(4, 1000)).unwrap_err();
	assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
}
