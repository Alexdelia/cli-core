use ui::{Piece, Plain, Prose, Serializer as _, StyledLine, THEME, Tone};

pub(crate) fn plain_prose(prose: Prose) -> String {
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Prose(prose)],
		tone: Tone::Normal,
	})
}
