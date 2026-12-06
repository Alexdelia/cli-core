use crate::{Hue, Mark, Meaning, ShownColor, StyleKey, ThemeEntry, Weight};

fn shown(hue: Hue, weight: Weight) -> ShownColor {
	ShownColor::of(&ThemeEntry {
		hue,
		key: StyleKey::new("demo.entry"),
		mark: Mark::none(),
		meaning: Meaning::Neutral,
		weight,
	})
}

#[test]
fn shown_color_reads_hue_then_weight() {
	let table = [
		(Hue::Red, Weight::Dim, ShownColor::Hue(Hue::Red)),
		(Hue::Default, Weight::Bold, ShownColor::Default),
		(Hue::Default, Weight::BoldDim, ShownColor::Dim),
		(Hue::Default, Weight::Dim, ShownColor::Dim),
		(Hue::Default, Weight::Italic, ShownColor::Default),
		(Hue::Default, Weight::Regular, ShownColor::Default),
		(Hue::Default, Weight::Reverse, ShownColor::Reverse),
	];
	for (hue, weight, expected) in table {
		assert_eq!(shown(hue, weight), expected, "{hue:?} {weight:?}");
	}
}
