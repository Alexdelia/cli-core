use std::num::NonZeroU16;

use ::console::{Color, Style};
use proptest::prelude::*;

use super::attribute::Attribute;
use super::child_style::ChildStyle;
use crate::core_theme::THEME;
use crate::event::{ChildLine, TransformId};
use crate::glyph::GlyphMode;
use crate::serializer::{Ansi, Serializer as _};
use crate::styled_line::StyledLine;
use crate::test_support::fixed_seed::fixed_seed;
use crate::test_support::sgr_parameter::sgr_parameter;
use crate::transform;

const RESET: &str = "\x1b[0m";

const PARAMETER_LIST: [&str; 26] = [
	"0",
	"1",
	"3",
	"4",
	"5",
	"7",
	"8",
	"9",
	"22",
	"23",
	"24",
	"25",
	"27",
	"28",
	"29",
	"31",
	"39",
	"41",
	"49",
	"91",
	"101",
	"38;5;208",
	"48;5;17",
	"38;2;1;2;3",
	"48;2;4;5;6",
	"38;5;3",
];

const VT100_BLIND_ATTRIBUTE_LIST: [Attribute; 3] =
	[Attribute::Blink, Attribute::Hidden, Attribute::Strike];

type CellLook = (vt100::Color, vt100::Color, bool, bool, bool, bool);

fn console_style(parameter: &str) -> Style {
	let mut style = ChildStyle::default();
	style.apply(&sgr_parameter(parameter));
	style.to_console()
}

#[test]
fn child_style_maps_to_console() {
	let table = [
		("31;1", Style::new().red().bold()),
		("38;5;208", Style::new().color256(208)),
		("38:2:1:2:3", Style::new().true_color(1, 2, 3)),
		("91", Style::new().color256(9)),
		("38;5;9", Style::new().color256(9)),
		("38;5;3", Style::new().yellow()),
		("48;5;4", Style::new().on_blue()),
		("104", Style::new().on_color256(12)),
		("48;5;17", Style::new().on_color256(17)),
		("48;2;4;5;6", Style::new().on_true_color(4, 5, 6)),
		(
			"9;8;7;5;4;3;2;1",
			Style::new()
				.bold()
				.dim()
				.italic()
				.underlined()
				.blink()
				.reverse()
				.hidden()
				.strikethrough(),
		),
		("4;31;42", Style::new().underlined().red().on_green()),
		("37;40", Style::new().white().on_black()),
		("", Style::new()),
	];
	for (parameter, expected) in table {
		assert_eq!(console_style(parameter), expected, "{parameter:?}");
	}
}

#[test]
fn curly_underline_becomes_underline() {
	assert_eq!(console_style("4:3"), Style::new().underlined());
}

#[test]
fn every_basic_index_keeps_its_named_color() {
	let named_list = [
		Color::Black,
		Color::Red,
		Color::Green,
		Color::Yellow,
		Color::Blue,
		Color::Magenta,
		Color::Cyan,
		Color::White,
	];
	for (index, named) in named_list.into_iter().enumerate() {
		assert_eq!(
			console_style(&format!("38;5;{index}")),
			Style::new().fg(named)
		);
	}
}

fn drawn(raw: &str) -> String {
	let transformed = transform::apply(
		&[TransformId::Default],
		&ChildLine::new(raw.as_bytes()),
		ChildStyle::default(),
	);
	Ansi::new(&THEME, GlyphMode::Ascii, true)
		.line(&StyledLine::child(transformed.into_line().unwrap()))
}

fn cell_look(text: &str) -> CellLook {
	let mut parser = vt100::Parser::new(NonZeroU16::MIN, NonZeroU16::new(8).unwrap(), 0);
	parser.process(text.as_bytes());
	let cell = parser.screen().cell(0, 0).unwrap();
	(
		cell.fgcolor(),
		cell.bgcolor(),
		cell.bold(),
		cell.italic(),
		cell.underline(),
		cell.inverse(),
	)
}

fn vt100_blind_look(text: &str) -> [bool; 3] {
	let end = transform::apply(
		&[TransformId::Default],
		&ChildLine::new(text.as_bytes()),
		ChildStyle::default(),
	)
	.end();
	VT100_BLIND_ATTRIBUTE_LIST.map(|attribute| end.attribute().contains(attribute))
}

proptest! {
	#![proptest_config(fixed_seed())]

	#[test]
	fn child_style_draws_like_the_raw_sequence(
		parameter_list in prop::collection::vec(prop::sample::select(PARAMETER_LIST.to_vec()), 1..5)
	) {
		let raw = format!("\x1b[{}mX", parameter_list.join("m\x1b["));
		prop_assert_eq!(cell_look(&drawn(&raw)), cell_look(&raw));
	}

	#[test]
	fn child_style_writes_the_attribute_vt100_cannot_see(
		parameter_list in prop::collection::vec(prop::sample::select(PARAMETER_LIST.to_vec()), 1..5)
	) {
		let raw = format!("\x1b[{}mX", parameter_list.join("m\x1b["));
		let drawn = drawn(&raw);
		let open = drawn.strip_suffix(RESET).unwrap_or(&drawn);
		prop_assert_eq!(vt100_blind_look(open), vt100_blind_look(&raw));
	}
}
