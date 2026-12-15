use crate::resource::{Outcome, label, outcome};
use crate::test_support::shown::plain;
#[cfg(feature = "report")]
use crate::test_support::shown::{ansi, markup};
use crate::{
	Ansi, GlyphMode, Joint, Piece, Plain, Serializer as _, StyledLine, THEME, Tone, label,
};

#[test]
fn outcome_ascii_word_padded_by_its_joint() {
	let line = StyledLine {
		piece_list: vec![
			Piece::Fragment(outcome::ok()),
			Piece::Joint(Joint::Pad(Outcome::Ok.style())),
			Piece::Joint(Joint::Space),
			Piece::Fragment(label(label!("git"))),
		],
		tone: Tone::Normal,
	};
	assert_eq!(Plain::new(&THEME).line(&line), "OK   git");
	assert_eq!(
		Ansi::new(&THEME, GlyphMode::Nerd, true).line(&line),
		"\x1b[32m\x1b[1m\u{f058}\x1b[0m \x1b[35m\x1b[1mgit\x1b[0m"
	);
}

#[test]
fn outcome_word_alone_has_no_padding() {
	assert_eq!(plain(outcome::ok()), "OK");
}

#[cfg(feature = "report")]
#[test]
fn cache_outcome_has_own_token_style_and_glyph() {
	assert_eq!(plain(outcome::cache()), "CACHE");
	assert_eq!(markup(outcome::cache()), "{outcome}CACHE{/}");
	assert_eq!(
		ansi(GlyphMode::Nerd, outcome::cache()),
		"\x1b[38;2;0;160;120m\x1b[1m\u{f1c0}\x1b[0m"
	);
	assert_eq!(
		ansi(GlyphMode::Ascii, outcome::cache()),
		"\x1b[38;2;0;160;120m\x1b[1mCACHE\x1b[0m"
	);
	assert_eq!(Outcome::Cache.style().as_str(), "outcome.cache");
	assert_ne!(Outcome::Cache.style(), Outcome::Ok.style());
	assert_ne!(Outcome::Cache.style(), Outcome::Skip.style());
}
