use std::ops::RangeInclusive;

use ::console::Color;
use anstyle_parse::Params;

use super::attribute::Attribute;
use super::child_style::ChildStyle;
use super::indexed_color::indexed_color;
use super::layer::{BACKGROUND, FOREGROUND};

const ATTRIBUTE_OFF_OFFSET: u8 = 20;
const DEFAULT_BACKGROUND: u8 = 49;
const DEFAULT_FOREGROUND: u8 = 39;
const DOUBLE_UNDERLINE: u8 = 21;
const INDEXED_MODE: u8 = 5;
const NORMAL_INTENSITY: u8 = 22;
const NO_UNDERLINE_STYLE: u16 = 0;
const RESET: u8 = 0;
const RGB_MODE: u8 = 2;
const UNDERLINE: u8 = Attribute::Underline.code();
const UNDERLINE_COLOR: u8 = 58;
const UNDERLINE_STYLE: RangeInclusive<u16> = 1..=5;

pub(super) fn apply_parameter(style: &mut ChildStyle, params: &Params) {
	let mut group_iter = params.iter().filter_map(<[u16]>::split_first);
	while let Some((&code, subparameter_list)) = group_iter.next() {
		if subparameter_list.is_empty() {
			apply_group(style, code, &mut group_iter);
		} else {
			apply_colon_group(style, code, subparameter_list);
		}
	}
}

fn apply_group<'parameter, I>(style: &mut ChildStyle, code: u16, group_iter: &mut I)
where
	I: Iterator<Item = (&'parameter u16, &'parameter [u16])>,
{
	let Some(short_code) = number(code) else {
		return;
	};
	if is_extended(short_code) {
		set_extended(
			style,
			short_code,
			extended_color(group_iter.by_ref().map(single)),
		);
	} else {
		apply_code(style, short_code);
	}
}

fn apply_colon_group(style: &mut ChildStyle, code: u16, subparameter_list: &[u16]) {
	let Some(short_code) = number(code) else {
		return;
	};
	if short_code == UNDERLINE {
		apply_underline_style(style, subparameter_list);
	} else {
		set_extended(style, short_code, colon_color(subparameter_list));
	}
}

fn apply_underline_style(style: &mut ChildStyle, subparameter_list: &[u16]) {
	match *subparameter_list {
		[NO_UNDERLINE_STYLE] => style.remove(Attribute::Underline),
		[underline] if UNDERLINE_STYLE.contains(&underline) => style.insert(Attribute::Underline),
		_ => {}
	}
}

const fn set_extended(style: &mut ChildStyle, code: u8, color: Option<Color>) {
	let Some(extended) = color else {
		return;
	};
	if code == FOREGROUND.extended() {
		style.set_fg(Some(extended));
	}
	if code == BACKGROUND.extended() {
		style.set_bg(Some(extended));
	}
}

fn apply_code(style: &mut ChildStyle, code: u8) {
	match code {
		RESET => style.reset(),
		DOUBLE_UNDERLINE => style.insert(Attribute::Underline),
		NORMAL_INTENSITY => {
			style.remove(Attribute::Bold);
			style.remove(Attribute::Dim);
		}
		DEFAULT_FOREGROUND => style.set_fg(None),
		DEFAULT_BACKGROUND => style.set_bg(None),
		_ => apply_color_or_attribute(style, code),
	}
}

fn apply_color_or_attribute(style: &mut ChildStyle, code: u8) {
	if let Some(color) = FOREGROUND.decode(code) {
		style.set_fg(Some(color));
		return;
	}
	if let Some(color) = BACKGROUND.decode(code) {
		style.set_bg(Some(color));
		return;
	}
	if let Some(attribute) = Attribute::from_code(code) {
		style.insert(attribute);
		return;
	}
	if let Some(attribute) = code
		.checked_sub(ATTRIBUTE_OFF_OFFSET)
		.and_then(Attribute::from_code)
	{
		style.remove(attribute);
	}
}

fn is_extended(code: u8) -> bool {
	[
		FOREGROUND.extended(),
		BACKGROUND.extended(),
		UNDERLINE_COLOR,
	]
	.contains(&code)
}

fn number(value: u16) -> Option<u8> {
	u8::try_from(value).ok()
}

fn single((value, subparameter_list): (&u16, &[u16])) -> Option<u8> {
	if subparameter_list.is_empty() {
		number(*value)
	} else {
		None
	}
}

fn extended_color<I>(mut value_iter: I) -> Option<Color>
where
	I: Iterator<Item = Option<u8>>,
{
	match value_iter.next()?? {
		INDEXED_MODE => value_iter.next()?.map(indexed_color),
		RGB_MODE => rgb(value_iter),
		_ => None,
	}
}

fn colon_color(subparameter_list: &[u16]) -> Option<Color> {
	match *subparameter_list {
		[mode, _colorspace, red, green, blue, ..] if number(mode) == Some(RGB_MODE) => {
			rgb([red, green, blue].into_iter().map(number))
		}
		_ => extended_color(subparameter_list.iter().copied().map(number)),
	}
}

fn rgb<I>(mut value_iter: I) -> Option<Color>
where
	I: Iterator<Item = Option<u8>>,
{
	Some(Color::TrueColor(
		value_iter.next()??,
		value_iter.next()??,
		value_iter.next()??,
	))
}
