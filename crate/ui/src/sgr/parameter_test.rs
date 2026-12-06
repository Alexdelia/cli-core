use ::console::Color;

use super::attribute::Attribute;
use super::child_style::ChildStyle;
use super::indexed_color::indexed_color;
use crate::test_support::sgr_parameter::sgr_parameter;

fn applied(start: ChildStyle, parameter: &str) -> ChildStyle {
	let mut style = start;
	style.apply(&sgr_parameter(parameter));
	style
}

fn styled(attribute_list: &[Attribute], fg: Option<Color>, bg: Option<Color>) -> ChildStyle {
	let mut style = ChildStyle::default();
	style.set_fg(fg);
	style.set_bg(bg);
	for &attribute in attribute_list {
		style.insert(attribute);
	}
	style
}

fn fg(color: Option<Color>) -> ChildStyle {
	styled(&[], color, None)
}

fn bg(color: Option<Color>) -> ChildStyle {
	styled(&[], None, color)
}

fn bold_red() -> ChildStyle {
	styled(&[Attribute::Bold], Some(Color::Red), None)
}

#[test]
fn sgr_parameter_table() {
	let default = ChildStyle::default();
	let bold_dim_red = styled(&[Attribute::Bold, Attribute::Dim], Some(Color::Red), None);
	let table = [
		(default, "1;31", bold_red()),
		(default, "38;5;208", fg(Some(Color::Color256(208)))),
		(default, "38;2;1;2;3", fg(Some(Color::TrueColor(1, 2, 3)))),
		(default, "38:2::1:2:3", fg(Some(Color::TrueColor(1, 2, 3)))),
		(default, "38:2:1:2:3", fg(Some(Color::TrueColor(1, 2, 3)))),
		(default, "38:5:208", fg(Some(Color::Color256(208)))),
		(default, "48:2::4:5:6", bg(Some(Color::TrueColor(4, 5, 6)))),
		(bold_red(), "", default),
		(bold_red(), "0", default),
		(bold_red(), "1;0;31", fg(Some(Color::Red))),
		(bold_dim_red, "22", fg(Some(Color::Red))),
		(bold_red(), "39", styled(&[Attribute::Bold], None, None)),
		(default, "91", fg(Some(Color::Color256(9)))),
		(default, "48;5;4", bg(Some(Color::Blue))),
		(bold_red(), "73", bold_red()),
		(bold_red(), "38;5", bold_red()),
		(bold_red(), "38;2;1", bold_red()),
		(default, "1;31;58;2;255;0;0", bold_red()),
		(
			default,
			"4;58;5;196",
			styled(&[Attribute::Underline], None, None),
		),
		(default, "4:3", styled(&[Attribute::Underline], None, None)),
		(default, "4:1", styled(&[Attribute::Underline], None, None)),
		(default, "4:5", styled(&[Attribute::Underline], None, None)),
		(
			styled(&[Attribute::Underline], Some(Color::Red), None),
			"4:0",
			fg(Some(Color::Red)),
		),
	];
	for (start, parameter, expected) in table {
		assert_eq!(applied(start, parameter), expected, "{parameter:?}");
	}
}

#[test]
fn sgr_parameter_switches_each_attribute() {
	let default = ChildStyle::default();
	let table = [
		("1", "22", Attribute::Bold),
		("2", "22", Attribute::Dim),
		("3", "23", Attribute::Italic),
		("4", "24", Attribute::Underline),
		("21", "24", Attribute::Underline),
		("5", "25", Attribute::Blink),
		("7", "27", Attribute::Inverse),
		("8", "28", Attribute::Hidden),
		("9", "29", Attribute::Strike),
	];
	for (on, off, attribute) in table {
		let set = applied(default, on);
		assert_eq!(set, styled(&[attribute], None, None), "{on:?}");
		assert_eq!(applied(set, off), default, "{off:?}");
	}
}

#[test]
fn sgr_parameter_maps_each_color() {
	let default = ChildStyle::default();
	for index in 0..8_u8 {
		let bright = index + 8;
		assert_eq!(
			applied(default, &(30 + index).to_string()),
			fg(Some(indexed_color(index)))
		);
		assert_eq!(
			applied(default, &(40 + index).to_string()),
			bg(Some(indexed_color(index)))
		);
		assert_eq!(
			applied(default, &(90 + index).to_string()),
			fg(Some(Color::Color256(bright)))
		);
		assert_eq!(
			applied(default, &(100 + index).to_string()),
			bg(Some(Color::Color256(bright)))
		);
	}
	assert_eq!(applied(bg(Some(Color::Red)), "49"), default);
}

#[test]
fn sgr_parameter_ignores_malformed() {
	for parameter in [
		"6",
		"26",
		"300",
		"58;5;196",
		"58:2::1:2:3",
		"58",
		"59",
		"4:6",
		"4:1:2",
		"300:1",
		"38",
		"38;7",
		"38;5;300",
		"38;5:1;208",
		"38;2",
		"38;2;300;73",
		"38;2;1;300;73",
		"38;2;1;2",
		"38;2;1;2;300",
		"1:5:3",
		"38:5",
		"38:2:1:2",
		"38:7:1",
	] {
		assert_eq!(applied(bold_red(), parameter), bold_red(), "{parameter:?}");
	}
}
