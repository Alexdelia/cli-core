use ::console::Style;

use super::paint::paint;

#[test]
fn color_on_writes_hue_then_attribute() {
	assert_eq!(
		paint(&Style::new().green().bold(), "OK", true),
		"\x1b[32m\x1b[1mOK\x1b[0m"
	);
}

#[test]
fn color_off_writes_the_bare_text() {
	assert_eq!(paint(&Style::new().green().bold(), "OK", false), "OK");
}
