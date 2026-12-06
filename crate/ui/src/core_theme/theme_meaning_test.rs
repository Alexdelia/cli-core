use crate::THEME;
use crate::test_support::theme_meaning;

#[test]
fn core_theme_keeps_one_color_per_meaning() {
	theme_meaning(&THEME);
}
