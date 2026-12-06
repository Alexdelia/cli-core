use ::console::Style;

use crate::{Hue, Mark, Meaning, StyleKey, ThemeEntry, Tone, Weight};

const fn entry(hue: Hue, weight: Weight) -> ThemeEntry {
	ThemeEntry {
		hue,
		key: StyleKey::new("demo.entry"),
		mark: Mark {
			nerd: None,
			word: None,
		},
		meaning: Meaning::Neutral,
		weight,
	}
}

#[test]
fn pending_is_dim_italic_in_the_hue_of_normal() {
	let entry = entry(Hue::Cyan, Weight::Bold);
	assert_eq!(entry.style(Tone::Normal), Style::new().cyan().bold());
	assert_eq!(
		entry.style(Tone::Pending),
		Style::new().cyan().dim().italic()
	);
}

#[test]
fn hueless_pending_is_dim_italic() {
	let entry = entry(Hue::Default, Weight::BoldDim);
	assert_eq!(entry.style(Tone::Normal), Style::new().bold().dim());
	assert_eq!(entry.style(Tone::Pending), Style::new().dim().italic());
}
