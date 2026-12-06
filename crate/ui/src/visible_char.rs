use std::fmt::Write as _;
use std::ops::RangeInclusive;

const BIDI_EMBEDDING: RangeInclusive<char> = '\u{202a}'..='\u{202e}';
const BIDI_ISOLATE: RangeInclusive<char> = '\u{2066}'..='\u{2069}';
const C1: RangeInclusive<char> = '\u{80}'..='\u{9f}';

pub(crate) fn is_escaped(character: char) -> bool {
	character.is_ascii_control() || C1.contains(&character) || is_bidi(character)
}

pub(crate) fn push_visible(text: &mut String, character: char) {
	match character {
		'\n' => text.push_str("\\n"),
		'\r' => text.push_str("\\r"),
		'\t' => text.push_str("\\t"),
		'\x1b' => text.push_str("\\e"),
		bidi if is_bidi(bidi) => write!(text, "\\u{{{:x}}}", u32::from(bidi)).unwrap_or_default(),
		control if is_escaped(control) => {
			write!(text, "\\x{:02x}", u32::from(control)).unwrap_or_default();
		}
		shown => text.push(shown),
	}
}

fn is_bidi(character: char) -> bool {
	BIDI_EMBEDDING.contains(&character) || BIDI_ISOLATE.contains(&character)
}
