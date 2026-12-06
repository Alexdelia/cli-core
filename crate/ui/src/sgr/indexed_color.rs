use ::console::Color;

const NAMED_LIST: [Color; 8] = [
	Color::Black,
	Color::Red,
	Color::Green,
	Color::Yellow,
	Color::Blue,
	Color::Magenta,
	Color::Cyan,
	Color::White,
];

pub(super) fn indexed_color(index: u8) -> Color {
	NAMED_LIST
		.get(usize::from(index))
		.copied()
		.unwrap_or(Color::Color256(index))
}
