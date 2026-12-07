use ui::ChildLine;

use super::line_splitter::LineSplitter;

fn line_list(text_list: &[&str]) -> Vec<ChildLine> {
	text_list.iter().map(|text| ChildLine::new(*text)).collect()
}

fn pushed(byte_list: &[u8]) -> LineSplitter {
	let mut splitter = LineSplitter::default();
	drop(splitter.push(byte_list));
	splitter
}

#[test]
fn splitter_keeps_partial_line_across_a_push_boundary() {
	let mut splitter = LineSplitter::default();
	assert_eq!(splitter.push(b"a\nb"), line_list(&["a"]));
	assert_eq!(splitter.push(b"c\r\n\nd"), line_list(&["bc\r", ""]));
	assert_eq!(splitter.push(b"e"), line_list(&[]));
	assert_eq!(splitter.finish(), Some(ChildLine::new("de")));
	assert_eq!(splitter.finish(), None);
}

#[test]
fn splitter_ending_on_newline_has_nothing_to_flush() {
	let mut splitter = LineSplitter::default();
	assert_eq!(splitter.push(b"a\n"), line_list(&["a"]));
	assert_eq!(splitter.finish(), None);
}

#[test]
fn live_segment_after_last_carriage_return() {
	let mut splitter = pushed(b"a\rb");
	assert_eq!(splitter.live_segment(), Some(&b"b"[..]));
	drop(splitter.push(b"c"));
	assert_eq!(splitter.live_segment(), Some(&b"bc"[..]));
}

#[test]
fn live_segment_drops_trailing_carriage_return() {
	for byte_list in [&b"50%\r"[..], b"50%\r\r", b"a\r50%\r"] {
		assert_eq!(pushed(byte_list).live_segment(), Some(&b"50%"[..]));
	}
}

#[test]
fn live_segment_spans_a_push_boundary() {
	let mut splitter = pushed(b"a\r50");
	drop(splitter.push(b"%\r"));
	drop(splitter.push(b"\r"));
	assert_eq!(splitter.live_segment(), Some(&b"50%"[..]));
}

#[test]
fn no_live_segment_without_carriage_return() {
	assert_eq!(pushed(b"abc").live_segment(), None);
}

#[test]
fn live_segment_resets_at_line_end() {
	assert_eq!(pushed(b"a\rb\nc").live_segment(), None);
}

#[test]
fn live_segment_gone_after_finish() {
	let mut splitter = pushed(b"50%\r");
	drop(splitter.finish());
	assert_eq!(splitter.live_segment(), None);
}
