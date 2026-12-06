use std::collections::HashSet;

use super::pick_key::pick_key_list;

fn key_list(text_list: &[&str], width: usize) -> Vec<String> {
	let owned: Vec<String> = text_list.iter().map(|&text| text.to_owned()).collect();
	pick_key_list(&owned, width)
}

#[test]
fn key_is_cut_to_the_byte_width() {
	assert_eq!(key_list(&["develop", "DM-1"], 4), ["deve", "DM-1"]);
	assert_eq!(key_list(&["develop"], 10), ["develop"]);
}

#[test]
fn cut_never_splits_a_char() {
	assert_eq!(key_list(&["a\u{e725}b"], 3), ["a"]);
	assert_eq!(key_list(&["a\u{e725}b"], 4), ["a\u{e725}"]);
}

#[test]
fn key_equal_after_the_cut_gets_an_untypable_suffix() {
	let key_list = key_list(&["DM-123-a", "DM-123-b", "develop"], 7);
	assert_eq!(key_list, ["DM-123\u{1}", "DM-123\u{2}", "develop"]);
}

#[test]
fn suffix_skips_drawing_control() {
	let text_list = vec!["x".to_owned(); 27];
	let key_list = pick_key_list(&text_list, 1);
	assert_eq!(key_list[7], "\u{8}");
	assert_eq!(key_list[8], "\u{b}");
	assert!(
		key_list
			.iter()
			.all(|key| !key.contains(['\t', '\n', '\r', '\x1b']))
	);
}

#[test]
fn suffix_grows_a_digit_past_the_digit_count() {
	let text_list = vec!["same".to_owned(); 28];
	let key_list = pick_key_list(&text_list, 3);
	assert_eq!(key_list[0], "s\u{1}\u{1}");
	assert_eq!(key_list[27], "s\u{2}\u{1}");
	let unique: HashSet<&String> = key_list.iter().collect();
	assert_eq!(unique.len(), 28);
}

#[test]
fn width_narrower_than_the_suffix_keeps_only_the_suffix() {
	assert_eq!(key_list(&["ab", "ac"], 0), ["\u{1}", "\u{2}"]);
}
