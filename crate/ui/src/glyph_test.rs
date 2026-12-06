use clap::ValueEnum as _;

use crate::GlyphMode::{self, Ascii, Nerd};

type Case = (
	Option<&'static str>,
	bool,
	Option<&'static str>,
	Option<GlyphMode>,
	GlyphMode,
);

#[test]
fn glyph_mode_value_is_a_flag_value() {
	assert_eq!(GlyphMode::from_str("nerd", false), Ok(Nerd));
	assert_eq!(GlyphMode::from_str("ascii", false), Ok(Ascii));
	assert_eq!(
		GlyphMode::from_str("emoji", false),
		Err("invalid variant: emoji".to_owned())
	);
}

#[test]
fn glyph_mode_detection() {
	let table: [Case; 10] = [
		(Some("nerd"), true, Some("xterm-256color"), None, Nerd),
		(Some("nerd"), true, None, None, Nerd),
		(Some("nerd"), true, Some("linux"), None, Ascii),
		(Some("nerd"), false, Some("xterm-256color"), None, Ascii),
		(Some("ascii"), true, Some("xterm-256color"), None, Ascii),
		(None, true, Some("xterm-256color"), None, Ascii),
		(None, false, Some("linux"), Some(Nerd), Nerd),
		(
			Some("nerd"),
			true,
			Some("xterm-256color"),
			Some(Ascii),
			Ascii,
		),
		(Some("nerd"), true, Some("linux"), Some(Nerd), Nerd),
		(None, false, None, Some(Ascii), Ascii),
	];
	for (glyph_env, tty_projection_active, term, glyph_override, expected) in table {
		assert_eq!(
			GlyphMode::detect(glyph_env, tty_projection_active, term, glyph_override),
			expected,
			"{glyph_env:?} {tty_projection_active} {term:?} {glyph_override:?}"
		);
	}
}

#[test]
fn glyph_mode_lists_nerd_before_ascii() {
	let listed: Vec<(String, String)> = GlyphMode::value_variants()
		.iter()
		.filter_map(GlyphMode::to_possible_value)
		.map(|value| {
			(
				value.get_name().to_owned(),
				value.get_help().map_or_default(ToString::to_string),
			)
		})
		.collect();
	assert_eq!(
		listed,
		[
			("nerd".to_owned(), "nerd font icons".to_owned()),
			("ascii".to_owned(), "plain ASCII icons".to_owned()),
		]
	);
}
