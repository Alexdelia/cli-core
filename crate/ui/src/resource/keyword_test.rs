use crate::GlyphMode;
use crate::resource::keyword;
use crate::test_support::shown::{ansi, markup, plain};

#[test]
fn keyword_is_a_lowercase_word() {
	assert_eq!(plain(keyword::error()), "error");
	assert_eq!(markup(keyword::warning()), "{keyword}warning{/}");
}

#[test]
fn nerd_glyph_comes_before_the_word() {
	assert_eq!(
		ansi(GlyphMode::Nerd, keyword::error()),
		"\x1b[31m\x1b[1m\u{f057} error\x1b[0m"
	);
	assert_eq!(
		ansi(GlyphMode::Nerd, keyword::help()),
		"\x1b[36m\x1b[1mhelp\x1b[0m"
	);
}
