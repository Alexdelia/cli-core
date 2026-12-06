use std::ptr;

use super::visible_text::visible;

#[test]
fn visible_escapes_each_control_character() {
	assert_eq!(visible("a\nb\rc\x1bd\x07"), "a\\nb\\rc\\ed\\x07");
	assert_eq!(visible("\t\x00\x7f\x1f"), "\\t\\x00\\x7f\\x1f");
}

#[test]
fn c1_control_is_escaped() {
	assert_eq!(visible("a\u{9b}b"), "a\\x9bb");
	assert_eq!(visible("\u{80}\u{9f}"), "\\x80\\x9f");
}

#[test]
fn bidi_overrides_are_escaped() {
	assert_eq!(visible("a\u{202e}b"), "a\\u{202e}b");
	for bidi in [
		'\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{2066}', '\u{2067}', '\u{2068}',
		'\u{2069}',
	] {
		assert_eq!(
			visible(&bidi.to_string()),
			format!("\\u{{{:x}}}", u32::from(bidi))
		);
	}
}

#[test]
fn visible_borrows_clean_text() {
	let text = "plain text";
	assert!(ptr::eq(visible(text).as_ref(), text));
}
