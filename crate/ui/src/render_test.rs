use crate::test_support::demo_leaf::{
	DemoLeaf, DemoMissing, DemoSpan, DemoState, ICON, MISSING, NAME, STATE_OK, STATE_READY,
};
use crate::test_support::demo_theme::DEMO_BASE;
use crate::{
	Ansi, FragmentFlag, GlyphMode, Hue, Joint, Mark, Meaning, Piece, Plain, Serializer as _, Span,
	StyledLine, Theme, Tone, Weight, theme,
};

const SHORT_READY: Theme = theme![
	DEMO_BASE,
	(
		STATE_READY,
		Hue::Cyan,
		Weight::Bold,
		Meaning::InProgress,
		Mark {
			nerd: Some("\u{f144}"),
			word: Some("GO"),
		}
	),
];

fn line(piece_list: Vec<Piece>) -> StyledLine {
	StyledLine {
		piece_list,
		tone: Tone::Normal,
	}
}

fn shown(glyph: GlyphMode, color: bool, piece_list: Vec<Piece>) -> String {
	Ansi::new(&DEMO_BASE, glyph, color).line(&line(piece_list))
}

fn span_piece(span_list: Vec<Span>) -> Vec<Piece> {
	vec![Piece::Fragment(
		DemoSpan::new(FragmentFlag::None, span_list, "").into(),
	)]
}

#[test]
fn mark_shows_nerd_symbol_or_ascii_word() {
	let ok = || vec![Piece::Fragment(DemoState::Ok.into())];
	assert_eq!(shown(GlyphMode::Nerd, false, ok()), "\u{f058}");
	assert_eq!(shown(GlyphMode::Ascii, false, ok()), "OK");
	assert_eq!(Plain::new(&DEMO_BASE).line(&line(ok())), "OK");
}

#[test]
fn mark_falls_back_to_its_word_then_its_key_segment() {
	let idle = || vec![Piece::Fragment(DemoState::Idle.into())];
	assert_eq!(shown(GlyphMode::Nerd, false, idle()), "IDLE");
	assert_eq!(shown(GlyphMode::Ascii, false, idle()), "IDLE");
	let unmarked = || span_piece(vec![Span::Mark { style: NAME }]);
	assert_eq!(shown(GlyphMode::Nerd, false, unmarked()), "name");
	assert_eq!(shown(GlyphMode::Ascii, false, unmarked()), "name");
	let icon = || span_piece(vec![Span::Mark { style: ICON }]);
	assert_eq!(shown(GlyphMode::Nerd, false, icon()), "\u{f417}");
	assert_eq!(shown(GlyphMode::Ascii, false, icon()), "icon");
}

#[test]
fn prefix_is_empty_in_ascii() {
	let name = || vec![Piece::Fragment(DemoLeaf::new("x").into())];
	assert_eq!(shown(GlyphMode::Nerd, false, name()), "\u{f417} x");
	assert_eq!(shown(GlyphMode::Ascii, false, name()), "x");
	let unmarked = || span_piece(vec![Span::Prefix { style: NAME }]);
	assert_eq!(shown(GlyphMode::Nerd, false, unmarked()), "");
}

#[test]
fn missing_style_key_renders_unstyled() {
	let missing = || vec![Piece::Fragment(DemoMissing.into())];
	assert_eq!(shown(GlyphMode::Nerd, true, missing()), "missing text");
	assert_eq!(shown(GlyphMode::Ascii, true, missing()), "missing text");
	assert_eq!(
		shown(
			GlyphMode::Ascii,
			false,
			vec![Piece::Joint(Joint::Pad(MISSING))]
		),
		""
	);
}

#[test]
fn pad_column_comes_from_theme_mark_word() {
	let padded = |state: DemoState, key| {
		vec![
			Piece::Fragment(state.into()),
			Piece::Joint(Joint::Pad(key)),
			Piece::Joint(Joint::Colon),
			Piece::Joint(Joint::Space),
			Piece::Joint(Joint::Tab),
		]
	};
	assert_eq!(
		shown(GlyphMode::Ascii, false, padded(DemoState::Ok, STATE_OK)),
		"OK   : \t"
	);
	assert_eq!(
		shown(
			GlyphMode::Ascii,
			false,
			padded(DemoState::Ready, STATE_READY)
		),
		"READY: \t"
	);
	assert_eq!(
		shown(GlyphMode::Nerd, false, padded(DemoState::Ok, STATE_OK)),
		"\u{f058}: \t"
	);
}

#[test]
fn pad_without_any_mark_word_in_its_group_is_empty() {
	let pad = vec![Piece::Joint(Joint::Pad(ICON))];
	assert_eq!(shown(GlyphMode::Ascii, false, pad), "");
}

#[test]
fn pad_column_ignores_a_shadowed_base_mark_word() {
	let padded = vec![
		Piece::Fragment(DemoState::Ok.into()),
		Piece::Joint(Joint::Pad(STATE_OK)),
		Piece::Joint(Joint::Colon),
	];
	assert_eq!(Plain::new(&SHORT_READY).line(&line(padded)), "OK  :");
}

#[test]
fn pad_span_fills_the_ascii_mark_column_unstyled() {
	let padded = || {
		span_piece(vec![
			Span::Mark { style: STATE_OK },
			Span::Pad { style: STATE_OK },
			Span::text(NAME, "x"),
		])
	};
	assert_eq!(
		shown(GlyphMode::Ascii, true, padded()),
		"\u{1b}[32m\u{1b}[1mOK\u{1b}[0m   \u{1b}[35m\u{1b}[1mx\u{1b}[0m"
	);
	assert_eq!(shown(GlyphMode::Nerd, false, padded()), "\u{f058}x");
	assert_eq!(
		Span::Pad { style: STATE_OK }.redacted(),
		Span::Pad { style: STATE_OK }
	);
}

#[test]
fn text_span_control_character_is_escaped_at_render_tab_kept() {
	let stored = || {
		span_piece(vec![Span::text(
			NAME,
			"a\x1b]0;title\x07b\rc\n\u{9b}d\u{202e}\te",
		)])
	};
	let escaped = "a\\e]0;title\\x07b\\rc\\n\\x9bd\\u{202e}\te";
	assert_eq!(shown(GlyphMode::Ascii, false, stored()), escaped);
	assert_eq!(
		shown(GlyphMode::Nerd, true, stored()),
		format!("\u{1b}[35m\u{1b}[1m{escaped}\u{1b}[0m")
	);
	assert_eq!(Plain::new(&DEMO_BASE).line(&line(stored())), escaped);
}
