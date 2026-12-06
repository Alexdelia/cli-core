use crate::resource::separator;
use crate::test_support::shown::line_of;
use crate::{Ansi, GlyphMode, Serializer as _, THEME};

#[test]
fn separator_is_dim() {
	let line = line_of(vec![
		separator::bar(),
		separator::dollar(),
		separator::equals(),
		separator::slash(),
		separator::ellipsis(),
		separator::arrow(),
	]);
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Ascii, true).line(&line),
		"\x1b[2m|$=/...->\x1b[0m"
	);
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Nerd, true).line(&line),
		"\x1b[2m|$=/\u{2026}->\x1b[0m"
	);
}
