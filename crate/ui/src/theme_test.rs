use crate::test_support::demo_leaf::{DemoLeaf, DemoSpan, NAME, STATE_OK};
use crate::test_support::demo_theme::{APP_ONLY, DEMO_APP, DEMO_BASE};
use crate::{
	Ansi, FragmentFlag, GlyphMode, Hue, Meaning, Piece, Serializer as _, Span, StyledLine, Theme,
	Tone, Weight, prose, theme,
};

const GATED: Theme = theme![
	DEMO_BASE,
	#[cfg(any())]
	(APP_ONLY, Hue::Yellow, Weight::Regular, Meaning::Warning),
	#[cfg(all())]
	(NAME, Hue::Blue, Weight::Regular, Meaning::Info),
];

fn colored(theme: &'static Theme, piece: Piece) -> String {
	Ansi::new(theme, GlyphMode::Ascii, true).line(&StyledLine {
		piece_list: vec![piece],
		tone: Tone::Normal,
	})
}

#[test]
fn app_theme_entry_wins_over_base() {
	assert_eq!(DEMO_BASE.entry(NAME.as_str()).unwrap().hue, Hue::Magenta);
	assert_eq!(DEMO_APP.entry(NAME.as_str()).unwrap().hue, Hue::Blue);
	assert_eq!(DEMO_APP.entry(STATE_OK.as_str()).unwrap().hue, Hue::Green);
	assert_eq!(DEMO_APP.entry(APP_ONLY.as_str()).unwrap().hue, Hue::Yellow);
	assert_eq!(DEMO_BASE.entry(APP_ONLY.as_str()), None);
	let name = || Piece::Fragment(DemoLeaf::new("x").into());
	assert_eq!(colored(&DEMO_BASE, name()), "\x1b[35m\x1b[1mx\x1b[0m");
	assert_eq!(colored(&DEMO_APP, name()), "\x1b[34mx\x1b[0m");
	let app_only = || {
		let span_list = vec![Span::Text {
			style: APP_ONLY,
			text: "new".to_owned(),
		}];
		Piece::Fragment(DemoSpan::new(FragmentFlag::None, span_list, "new").into())
	};
	assert_eq!(colored(&DEMO_BASE, app_only()), "new");
	assert_eq!(colored(&DEMO_APP, app_only()), "\x1b[33mnew\x1b[0m");
}

#[test]
fn entry_list_holds_own_entry_then_unshadowed_base() {
	let key_list: Vec<&str> = DEMO_APP
		.entry_list()
		.iter()
		.map(|entry| entry.key.as_str())
		.collect();
	assert_eq!(
		key_list,
		[
			"demo.app_only",
			"demo.name",
			"demo.icon",
			"demo.secret",
			"demo_state.idle",
			"demo_state.ok",
			"demo_state.ready",
		]
	);
}

#[test]
fn theme_without_base_finds_only_its_own_entry() {
	assert_eq!(DEMO_BASE.entry("demo.unknown"), None);
	assert_eq!(DEMO_BASE.entry_list().len(), 6);
	let line = prose!("{}", DemoLeaf::new("y"));
	assert_eq!(colored(&DEMO_APP, Piece::Prose(line)), "\x1b[34my\x1b[0m");
}

#[test]
fn cfg_attribute_gates_a_theme_entry() {
	assert_eq!(GATED.entry(APP_ONLY.as_str()), None);
	assert_eq!(GATED.entry(NAME.as_str()).unwrap().hue, Hue::Blue);
}
