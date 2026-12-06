use ::console::Color;

use crate::Hue;

#[test]
fn hue_maps_to_console_color() {
	let table = [
		(Hue::Black, Some(Color::Black)),
		(Hue::Blue, Some(Color::Blue)),
		(Hue::Cyan, Some(Color::Cyan)),
		(Hue::Default, None),
		(Hue::Green, Some(Color::Green)),
		(Hue::Magenta, Some(Color::Magenta)),
		(Hue::Red, Some(Color::Red)),
		(Hue::True(1, 2, 3), Some(Color::TrueColor(1, 2, 3))),
		(Hue::White, Some(Color::White)),
		(Hue::Yellow, Some(Color::Yellow)),
	];
	for (hue, expected) in table {
		assert_eq!(hue.color(), expected, "{hue:?}");
	}
}
