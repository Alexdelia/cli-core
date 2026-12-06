use std::mem;

use crate::fragment::Fragment;
use crate::prose::Prose;
use crate::prose_part::ProsePart;

#[must_use]
pub const fn accepts(format: &str, argument_count: usize) -> bool {
	let mut rest = format.as_bytes();
	let mut placeholder_count: usize = 0;
	while let Some((&current, tail)) = rest.split_first() {
		rest = match (current, tail.split_first()) {
			(b'{', Some((&b'}', after))) => {
				placeholder_count = placeholder_count.saturating_add(1);
				after
			}
			(b'{', Some((&b'{', after))) | (b'}', Some((&b'}', after))) => after,
			(b'{' | b'}', _) => return false,
			_ => tail,
		};
	}
	placeholder_count == argument_count
}

#[must_use]
pub fn interleave<const N: usize>(format: &'static str, argument_list: [Fragment; N]) -> Prose {
	assert!(
		accepts(format, N),
		"prose format needs one fragment argument per placeholder and no stray brace"
	);
	let mut part_list = Vec::new();
	let mut text = String::new();
	let mut argument_iter = argument_list.into_iter();
	let mut char_iter = format.chars().peekable();
	while let Some(current) = char_iter.next() {
		let pair =
			char_iter.next_if(|next| matches!((current, next), ('{', '}' | '{') | ('}', '}')));
		if (current, pair) == ('{', Some('}')) {
			push_text(&mut part_list, &mut text);
			part_list.extend(argument_iter.next().map(ProsePart::Fragment));
		} else {
			text.push(current);
		}
	}
	push_text(&mut part_list, &mut text);
	Prose::new(part_list)
}

fn push_text(part_list: &mut Vec<ProsePart>, text: &mut String) {
	if !text.is_empty() {
		part_list.push(ProsePart::Text(mem::take(text)));
	}
}
