use super::demo_theme::{DEMO_APP, DEMO_BASE};
use super::theme_meaning;
use crate::{Hue, Mark, Meaning, StyleKey, Theme, Weight, theme};

const FIRST: StyleKey = StyleKey::new("demo.first");
const SECOND: StyleKey = StyleKey::new("demo.second");

const TWO_BRAND_COLOR: Theme = theme![
	(FIRST, Hue::Red, Weight::Bold, Meaning::Brand("demo")),
	(SECOND, Hue::Blue, Weight::Bold, Meaning::Brand("demo")),
];

const WRONG_MEANING_COLOR: Theme =
	theme![DEMO_BASE, (FIRST, Hue::Red, Weight::Bold, Meaning::Passed),];

const SHARED_SIBLING_GLYPH: Theme = theme![
	(
		FIRST,
		Hue::Green,
		Weight::Bold,
		Meaning::Passed,
		Mark {
			nerd: Some("\u{f058}"),
			word: Some("OK"),
		}
	),
	(
		SECOND,
		Hue::Red,
		Weight::Bold,
		Meaning::Failed,
		Mark {
			nerd: Some("\u{f058}"),
			word: Some("KO"),
		}
	),
];

#[test]
fn theme_meaning_accepts_the_demo_theme() {
	theme_meaning(&DEMO_BASE);
	theme_meaning(&DEMO_APP);
}

#[test]
#[should_panic(
	expected = "demo.first and demo.second mean Brand(\"demo\") but show Hue(Red) and Hue(Blue)"
)]
fn theme_meaning_rejects_two_colors_for_one_meaning() {
	theme_meaning(&TWO_BRAND_COLOR);
}

#[test]
#[should_panic(expected = "demo.first means Passed but shows Hue(Red), not Hue(Green)")]
fn theme_meaning_rejects_a_meaning_shown_in_another_color() {
	theme_meaning(&WRONG_MEANING_COLOR);
}

#[test]
#[should_panic(expected = "demo.first and demo.second share the glyph \"\\u{f058}\"")]
fn theme_meaning_rejects_one_glyph_for_two_sibling_marks() {
	theme_meaning(&SHARED_SIBLING_GLYPH);
}
