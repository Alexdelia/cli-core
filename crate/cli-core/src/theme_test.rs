use ui::test_support::{
	LEAF_PATH_LIST, PLAIN_KEY_LIST, catalog, sample_list, theme_coverage, theme_meaning,
};

use crate::THEME;

fn key_list(theme: &ui::Theme) -> Vec<&'static str> {
	theme
		.entry_list()
		.iter()
		.map(|entry| entry.key.as_str())
		.collect()
}

#[test]
fn theme_carries_the_ui_entries() {
	assert_eq!(key_list(&THEME), key_list(&ui::THEME));
}

#[test]
fn theme_keeps_every_meaning_on_its_color() {
	theme_meaning(&THEME);
}

#[test]
fn theme_covers_every_core_sample() {
	theme_coverage(&THEME, &sample_list(), PLAIN_KEY_LIST, LEAF_PATH_LIST);
}

#[test]
fn catalog_renders_like_the_ui_theme() {
	assert_eq!(
		catalog(&THEME, &sample_list()),
		catalog(&ui::THEME, &sample_list())
	);
}
