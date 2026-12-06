use std::collections::HashMap;

const DRAWING_CONTROL_LIST: [char; 4] = ['\t', '\n', '\r', '\x1b'];
const UNTYPABLE_FIRST: char = '\x01';
const UNTYPABLE_LAST: char = '\x1f';

pub(crate) fn pick_key_list(text_list: &[String], width: usize) -> Vec<String> {
	let cut_list: Vec<&str> = text_list.iter().map(|text| cut(text, width)).collect();
	let mut seen_count: HashMap<&str, usize> = HashMap::new();
	for &key in &cut_list {
		let count = seen_count.entry(key).or_default();
		*count = count.saturating_add(1);
	}
	let digit_list = untypable_digit_list();
	let suffix_width = digit_count(text_list.len(), digit_list.len());
	text_list
		.iter()
		.zip(&cut_list)
		.enumerate()
		.map(|(index, (text, &key))| {
			if seen_count.get(key) == Some(&1) {
				key.to_owned()
			} else {
				let prefix = cut(text, width.saturating_sub(suffix_width));
				format!("{prefix}{}", suffix(index, suffix_width, &digit_list))
			}
		})
		.collect()
}

const fn cut(text: &str, byte_count: usize) -> &str {
	text.split_at(text.floor_char_boundary(byte_count)).0
}

fn untypable_digit_list() -> Vec<char> {
	(UNTYPABLE_FIRST..=UNTYPABLE_LAST)
		.filter(|character| !DRAWING_CONTROL_LIST.contains(character))
		.collect()
}

const fn digit_count(item_count: usize, base: usize) -> usize {
	let mut count: usize = 1;
	let mut reach = base;
	while reach < item_count {
		reach = reach.saturating_mul(base);
		count = count.saturating_add(1);
	}
	count
}

fn suffix(index: usize, width: usize, digit_list: &[char]) -> String {
	let base = digit_list.len();
	let mut rest = index;
	let mut digit_rev: Vec<char> = Vec::with_capacity(width);
	for _ in 0..width {
		digit_rev.extend(
			rest.checked_rem(base)
				.and_then(|digit| digit_list.get(digit)),
		);
		rest = rest.checked_div(base).unwrap_or(0);
	}
	digit_rev.into_iter().rev().collect()
}
