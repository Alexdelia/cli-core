use std::io::{self, ErrorKind, Read};

use crate::ContentHash;

const ABC_HEX: &str = "06b05ab6733a618578af5f94892f3950";

struct ScriptedReader {
	outcome_list: Vec<io::Result<&'static [u8]>>,
}

impl Read for ScriptedReader {
	fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
		self.outcome_list.pop().unwrap_or(Ok(&[])).map(|chunk| {
			buf[..chunk.len()].copy_from_slice(chunk);
			chunk.len()
		})
	}
}

#[test]
fn content_hash_is_xxh3_128_hex() {
	assert_eq!(ContentHash::of(b"abc").to_string(), ABC_HEX);
}

#[test]
fn reader_hash_matches_the_hash_of_the_whole_across_the_buffer_boundary() {
	let content = vec![7_u8; 200_000];
	let streamed = ContentHash::of_reader(content.as_slice()).unwrap();
	assert_eq!(streamed, ContentHash::of(&content));
}

#[test]
fn interrupted_read_is_retried() {
	let reader = ScriptedReader {
		outcome_list: vec![Ok(b"c"), Err(ErrorKind::Interrupted.into()), Ok(b"ab")],
	};
	let streamed = ContentHash::of_reader(reader).unwrap();
	assert_eq!(streamed, ContentHash::of(b"abc"));
}

#[test]
fn reader_error_is_returned() {
	let reader = ScriptedReader {
		outcome_list: vec![Err(ErrorKind::PermissionDenied.into())],
	};
	let error = ContentHash::of_reader(reader).unwrap_err();
	assert_eq!(error.kind(), ErrorKind::PermissionDenied);
}

#[test]
fn serde_round_trips_as_the_hex_text() {
	let hash = ContentHash::of(b"abc");
	let text = serde_json::to_string(&hash).unwrap();
	assert_eq!(text, format!("\"{ABC_HEX}\""));
	assert_eq!(serde_json::from_str::<ContentHash>(&text).unwrap(), hash);
}

#[test]
fn serde_refuses_any_other_text() {
	for text in ["\"zz\"", "\"06B0\"", "\"0\"", "5"] {
		drop(serde_json::from_str::<ContentHash>(text).unwrap_err());
	}
}

#[test]
fn parse_reads_only_the_displayed_form() {
	assert_eq!(ContentHash::parse(ABC_HEX), Some(ContentHash::of(b"abc")));
	for text in [
		"",
		"+0",
		"../x",
		&ABC_HEX.to_uppercase(),
		ABC_HEX.trim_start_matches('0'),
		&format!("{ABC_HEX}0"),
	] {
		assert_eq!(ContentHash::parse(text), None, "{text}");
	}
}
