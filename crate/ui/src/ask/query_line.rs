use crate::piece::Piece;
use crate::resource::prompt;
use crate::shown_text::ShownText;
use crate::styled_line::StyledLine;
use crate::tone::Tone;

const CELL_PAST_THE_END: char = ' ';

pub(crate) fn query_line(query: &str, caret_byte: usize, color: bool) -> StyledLine {
	let (head, rest) = query.split_at_checked(caret_byte).unwrap_or((query, ""));
	let mut tail = rest.chars();
	let caret = if color {
		prompt::caret(tail.next().unwrap_or(CELL_PAST_THE_END))
	} else {
		prompt::caret_bar()
	};
	StyledLine {
		piece_list: vec![
			Piece::Shown(ShownText::plain(head)),
			Piece::Fragment(caret),
			Piece::Shown(ShownText::plain(tail.as_str())),
		],
		tone: Tone::Normal,
	}
}
