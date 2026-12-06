use super::drawn_line::DrawnLine;
use super::token::Token;
use crate::sgr::ChildStyle;
use crate::shown_text::ShownText;

pub(super) fn last_segment(
	token_list: Vec<Token>,
	start: ChildStyle,
) -> (Option<ShownText>, ChildStyle) {
	let mut style = start;
	let mut line = DrawnLine::default();
	for token in token_list {
		match token {
			Token::Backspace => line.back(),
			Token::CarriageReturn => line.end_segment(),
			Token::EraseLine => line.erase(),
			Token::EraseToLineEnd => line.erase_to_line_end(),
			Token::Sgr(parameter) => style.apply(&parameter),
			Token::Text(text) => line.write(style, text),
		}
	}
	(line.into_text(), style)
}

pub(crate) fn is_visible(text: &str) -> bool {
	!text.trim().is_empty()
}
