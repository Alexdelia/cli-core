use ::console::Style;

use super::attribute::Attribute;
use super::child_style::ChildStyle;

pub(super) fn console_style(child: ChildStyle) -> Style {
	let attributed = Attribute::ALL
		.into_iter()
		.filter(|&attribute| child.attribute().contains(attribute))
		.map(console_attribute)
		.fold(Style::new(), Style::attr);
	let colored = child.fg().into_iter().fold(attributed, Style::fg);
	child.bg().into_iter().fold(colored, Style::bg)
}

const fn console_attribute(attribute: Attribute) -> ::console::Attribute {
	match attribute {
		Attribute::Blink => ::console::Attribute::Blink,
		Attribute::Bold => ::console::Attribute::Bold,
		Attribute::Dim => ::console::Attribute::Dim,
		Attribute::Hidden => ::console::Attribute::Hidden,
		Attribute::Inverse => ::console::Attribute::Reverse,
		Attribute::Italic => ::console::Attribute::Italic,
		Attribute::Strike => ::console::Attribute::StrikeThrough,
		Attribute::Underline => ::console::Attribute::Underlined,
	}
}
