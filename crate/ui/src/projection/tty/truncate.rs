use std::iter::Peekable;
use std::str::Chars;

use crate::cell_width::cell_width;

const CSI_INTRODUCER: char = '[';
const ESCAPE: char = '\x1b';

pub(super) fn width<I>(char_iter: I) -> usize
where
	I: Iterator<Item = char>,
{
	char_iter.fold(0, |column, character| {
		column.saturating_add(cell_width(character, column))
	})
}

pub(super) fn truncate(text: &str, col_count: usize) -> String {
	let mut kept = String::with_capacity(text.len());
	let mut column: usize = 0;
	let mut full = false;
	let mut char_iter = text.chars().peekable();
	while let Some(character) = char_iter.next() {
		if character == ESCAPE && char_iter.peek() == Some(&CSI_INTRODUCER) {
			kept.push(character);
			copy_control_sequence(&mut char_iter, &mut kept);
			continue;
		}
		let cell_count = cell_width(character, column);
		full = full || column.saturating_add(cell_count) > col_count;
		if !full {
			kept.push(character);
			column = column.saturating_add(cell_count);
		}
	}
	kept
}

fn copy_control_sequence(char_iter: &mut Peekable<Chars<'_>>, kept: &mut String) {
	kept.extend(char_iter.next());
	for character in char_iter.by_ref() {
		kept.push(character);
		if ('@'..='~').contains(&character) {
			return;
		}
	}
}
