use super::version::version;
use crate::GlyphMode;
use crate::test_support::shown::{ansi, markup, plain};

#[test]
fn version_shows_control_character() {
	assert_eq!(plain(version("1.2\t3")), "1.2\\t3");
	assert_eq!(markup(version("1.98.0")), "{version}1.98.0{/}");
}

#[test]
fn version_carries_no_color() {
	assert_eq!(ansi(GlyphMode::Ascii, version("1.98.0")), "1.98.0");
}
