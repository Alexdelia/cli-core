use unicode_width::UnicodeWidthChar as _;

const TAB_STOP: usize = 8;

pub(crate) fn cell_width(character: char, column: usize) -> usize {
	if character == '\t' {
		TAB_STOP.saturating_sub(column.rem_euclid(TAB_STOP))
	} else {
		character.width().unwrap_or(0)
	}
}
