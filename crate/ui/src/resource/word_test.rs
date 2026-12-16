use serde_json::json;

use crate::resource::word;
use crate::test_support::shown::{ansi, markup, plain};
use crate::{Fragment, GlyphMode};

fn phrase_list() -> [(Fragment, &'static str, &'static str); 4] {
	[
		(word::cancelled(), "cancelled", "cancelled"),
		(word::eta(), "ETA", "eta"),
		(word::more(), "more", "more"),
		(
			word::not_touched_by_this_branch(),
			"not touched by this branch",
			"not_touched_by_this_branch",
		),
	]
}

#[test]
fn word_shows_its_phrase() {
	for (shown, text, _) in phrase_list() {
		assert_eq!(plain(shown.clone()), text);
		assert_eq!(markup(shown), format!("{{word}}{text}{{/}}"));
	}
}

#[test]
fn word_carries_no_color() {
	for (shown, text, _) in phrase_list() {
		assert_eq!(ansi(GlyphMode::Ascii, shown), text);
	}
}

#[test]
fn word_keeps_its_wire_name() {
	for (shown, _, wire) in phrase_list() {
		assert_eq!(shown.value(), &json!(wire));
	}
}
