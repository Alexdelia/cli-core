use crate::resource::{Outcome, label, outcome};
use crate::test_support::shown::plain;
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
