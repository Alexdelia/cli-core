use std::io;

use ui::{ChildLine, Stream};

use super::output_decoder::{OutputDecoder, PARTIAL_BYTE_LIMIT, READ_SIZE};
use crate::runner::{ChildChunk, ChildEvent};

const HUGE_READ_COUNT: usize = 160;

fn chunk(stream: Stream, byte_list: impl Into<Vec<u8>>) -> ChildEvent {
	ChildEvent::Chunk(ChildChunk {
		stream,
		line_list: vec![ChildLine::new(byte_list)],
		partial: None,
	})
}

fn partial(line_list: &[&str], byte_list: &[u8]) -> ChildEvent {
	ChildEvent::Chunk(ChildChunk {
		stream: Stream::Stdout,
		line_list: line_list.iter().map(|text| ChildLine::new(*text)).collect(),
		partial: Some(ChildLine::new(byte_list.to_vec())),
	})
}

fn decoded(decoder: &mut OutputDecoder, byte_list: &[u8]) -> Vec<ChildEvent> {
	let read = fed(decoder, byte_list);
	decoder.decode(Ok(read)).into_parts().0
}

fn fed(decoder: &mut OutputDecoder, byte_list: &[u8]) -> usize {
	decoder.buffer()[..byte_list.len()].copy_from_slice(byte_list);
	byte_list.len()
}

#[test]
fn decoder_flushes_partial_line_at_eof() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	let read = fed(&mut decoder, b"a\nb");
	let (first, first_closed) = decoder.decode(Ok(read)).into_parts();
	assert_eq!(first, [chunk(Stream::Stdout, "a")]);
	assert!(!first_closed);
	let (last, last_closed) = decoder.decode(Ok(0)).into_parts();
	assert_eq!(last, [chunk(Stream::Stdout, "b")]);
	assert!(last_closed);
}

#[test]
fn decoder_without_line_yields_no_event() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	let read = fed(&mut decoder, b"ab");
	assert_eq!(
		decoder.decode(Ok(read)).into_parts().0,
		Vec::<ChildEvent>::new()
	);
}

#[test]
fn read_error_ends_the_stream_with_its_partial_line() {
	let mut decoder = OutputDecoder::new(Stream::Stderr);
	let read = fed(&mut decoder, b"par");
	assert_eq!(
		decoder.decode(Ok(read)).into_parts().0,
		Vec::<ChildEvent>::new()
	);
	let (last, last_closed) = decoder
		.decode(Err(io::Error::other("read broke")))
		.into_parts();
	assert_eq!(
		last,
		[
			chunk(Stream::Stderr, "par"),
			ChildEvent::ReadFailed {
				stream: Stream::Stderr,
				message: "read broke".to_owned(),
			},
		]
	);
	assert!(last_closed);
}

#[test]
fn decoder_sends_changed_partial_once() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(decoded(&mut decoder, b"1/8\r"), [partial(&[], b"1/8")]);
	assert_eq!(decoded(&mut decoder, b"1/8\r"), Vec::<ChildEvent>::new());
}

#[test]
fn decoder_partial_follows_completed_line() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(
		decoded(&mut decoder, b"done\n2/8\r"),
		[partial(&["done"], b"2/8")]
	);
}

#[test]
fn decoder_resends_same_partial_after_line_end() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(decoded(&mut decoder, b"1/8\r"), [partial(&[], b"1/8")]);
	assert_eq!(
		decoded(&mut decoder, b"\n1/8\r"),
		[partial(&["1/8\r"], b"1/8")]
	);
}

#[test]
fn decoder_sends_erased_segment() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(decoded(&mut decoder, b"50%\r"), [partial(&[], b"50%")]);
	assert_eq!(decoded(&mut decoder, b"\x1b[K"), [partial(&[], b"\x1b[K")]);
}

#[test]
fn huge_redrawn_line_sends_one_capped_partial() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	let mut event_list = decoded(&mut decoder, b"\r");
	let read = vec![b'x'; READ_SIZE];
	for _ in 0..HUGE_READ_COUNT {
		event_list.extend(decoded(&mut decoder, &read));
	}
	assert_eq!(event_list, [partial(&[], &[b'x'; PARTIAL_BYTE_LIMIT])]);
	let mut whole_line = b"\r".to_vec();
	whole_line.resize(1 + HUGE_READ_COUNT * READ_SIZE, b'x');
	let last = decoder.decode(Ok(0)).into_parts().0;
	assert_eq!(last.len(), 1);
	assert_eq!(last, [chunk(Stream::Stdout, whole_line)]);
}

#[test]
fn partial_cap_respects_utf8_boundary() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	let mut byte_list = b"\r".to_vec();
	byte_list.extend([b'x'; PARTIAL_BYTE_LIMIT - 1]);
	byte_list.extend("\u{e9}".as_bytes());
	assert_eq!(
		decoded(&mut decoder, &byte_list),
		[partial(&[], &[b'x'; PARTIAL_BYTE_LIMIT - 1])]
	);
}

#[test]
fn partial_cap_keeps_limit_inside_invalid_continuation_run() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	let mut byte_list = b"\r".to_vec();
	byte_list.extend([0x80; PARTIAL_BYTE_LIMIT + 1]);
	assert_eq!(
		decoded(&mut decoder, &byte_list),
		[partial(&[], &[0x80; PARTIAL_BYTE_LIMIT])]
	);
}

#[test]
fn partial_waits_for_char_split_across_a_read_boundary() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(decoded(&mut decoder, b"\ra\xc3"), [partial(&[], b"a")]);
	assert_eq!(
		decoded(&mut decoder, b"\xa9"),
		[partial(&[], "a\u{e9}".as_bytes())]
	);
}

#[test]
fn held_back_lead_byte_released_by_next_char() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(decoded(&mut decoder, b"\ra\xc3"), [partial(&[], b"a")]);
	assert_eq!(decoded(&mut decoder, b"b"), [partial(&[], b"a\xc3b")]);
}

#[test]
fn partial_waits_for_long_char_split_across_a_read_boundary() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(
		decoded(&mut decoder, b"\r\xe2\x96"),
		Vec::<ChildEvent>::new()
	);
	assert_eq!(
		decoded(&mut decoder, b"\x88"),
		[partial(&[], "\u{2588}".as_bytes())]
	);
	let mut emoji_decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(
		decoded(&mut emoji_decoder, b"\r\xf0\x9f\x98"),
		Vec::<ChildEvent>::new()
	);
	assert_eq!(
		decoded(&mut emoji_decoder, b"\x80"),
		[partial(&[], "\u{1f600}".as_bytes())]
	);
}

#[test]
fn passing_through_decoder_sends_each_byte_before_its_line() {
	let mut decoder = OutputDecoder::new(Stream::Stdout).passing_through();
	assert_eq!(
		decoded(&mut decoder, b"a\r\nb"),
		[
			ChildEvent::Raw(b"a\r\nb".to_vec()),
			chunk(Stream::Stdout, "a\r")
		]
	);
	assert_eq!(
		decoded(&mut decoder, b"c"),
		[ChildEvent::Raw(b"c".to_vec())]
	);
	assert_eq!(
		decoder.decode(Ok(0)).into_parts().0,
		[chunk(Stream::Stdout, "bc")]
	);
}

#[test]
fn quiet_decoder_sends_exact_bytes_then_an_empty_end() {
	let bytes = |byte_list: &[u8]| ChildEvent::Bytes {
		byte_list: byte_list.to_vec(),
		stream: Stream::Stderr,
	};
	let mut decoder = OutputDecoder::new(Stream::Stderr).quiet();
	for read in [b"a\r\n\n\xe2\x82".as_slice(), b"\xac"] {
		assert_eq!(decoded(&mut decoder, read), [bytes(read)]);
	}
	let (last, last_closed) = decoder
		.decode(Err(io::Error::other("read broke")))
		.into_parts();
	assert_eq!(
		last,
		[
			bytes(b""),
			ChildEvent::ReadFailed {
				stream: Stream::Stderr,
				message: "read broke".to_owned(),
			},
		]
	);
	assert!(last_closed);
}

#[test]
fn decoder_eof_flushes_partial_as_line() {
	let mut decoder = OutputDecoder::new(Stream::Stdout);
	assert_eq!(decoded(&mut decoder, b"50%\r"), [partial(&[], b"50%")]);
	let (last, last_closed) = decoder.decode(Ok(0)).into_parts();
	assert_eq!(last, [chunk(Stream::Stdout, "50%\r")]);
	assert!(last_closed);
}
