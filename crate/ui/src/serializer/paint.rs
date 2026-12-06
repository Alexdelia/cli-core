use ::console::Style;

pub(crate) fn paint(style: &Style, text: &str, color: bool) -> String {
	style.apply_to(text).force_styling(color).to_string()
}
