use crate::{
	Ansi, Fragment, GlyphMode, Markup, Piece, Plain, Serializer as _, StyledLine, THEME, Tone,
};

pub(crate) fn line_of(fragment_list: Vec<Fragment>) -> StyledLine {
	StyledLine {
		piece_list: fragment_list.into_iter().map(Piece::Fragment).collect(),
		tone: Tone::Normal,
	}
}

pub(crate) fn plain(fragment: Fragment) -> String {
	Plain::new(&THEME).line(&line_of(vec![fragment]))
}

pub(crate) fn markup(fragment: Fragment) -> String {
	Markup::new(&THEME).line(&line_of(vec![fragment]))
}

pub(crate) fn ansi(glyph: GlyphMode, fragment: Fragment) -> String {
	Ansi::new(&THEME, glyph, true).line(&line_of(vec![fragment]))
}

pub(crate) fn plain_line(line: &StyledLine) -> String {
	Plain::new(&THEME).line(line)
}

pub(crate) fn markup_line(line: &StyledLine) -> String {
	Markup::new(&THEME).line(line)
}

pub(crate) fn ansi_line(glyph: GlyphMode, line: &StyledLine) -> String {
	Ansi::new(&THEME, glyph, true).line(line)
}

pub(crate) fn plain_list(line_list: &[StyledLine]) -> Vec<String> {
	line_list.iter().map(plain_line).collect()
}
