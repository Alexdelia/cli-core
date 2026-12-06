use super::{Plain, Serializer as _};
use crate::core_theme::THEME;
use crate::piece::Piece;
use crate::prose::Prose;
use crate::styled_line::StyledLine;
use crate::tone::Tone;

pub(crate) fn plain_text(prose: &Prose) -> String {
	Plain::new(&THEME).line(&StyledLine {
		piece_list: vec![Piece::Prose(prose.clone())],
		tone: Tone::Normal,
	})
}
