use super::truncate::{truncate, width};

#[test]
fn width_counts_each_cell() {
	assert_eq!(width("".chars()), 0);
	assert_eq!(width("ab\tc".chars()), 9);
	assert_eq!(width("a\u{4e2d}e\u{301}".chars()), 4);
}

#[test]
fn short_line_is_kept() {
	assert_eq!(truncate("abc", 4), "abc");
	assert_eq!(truncate("abcd", 4), "abcd");
}

#[test]
fn long_line_is_cut_at_col_count() {
	assert_eq!(truncate("abcdef", 4), "abcd");
	assert_eq!(truncate("abc", 0), "");
}

#[test]
fn escape_is_kept_and_not_counted() {
	assert_eq!(
		truncate("\x1b[1;32mOK\x1b[0m build", 4),
		"\x1b[1;32mOK\x1b[0m b"
	);
	assert_eq!(truncate("ab\x1b[31mcd\x1b[0m", 1), "a\x1b[31m\x1b[0m");
}

#[test]
fn unterminated_escape_is_kept() {
	assert_eq!(truncate("a\x1b[3", 1), "a\x1b[3");
	assert_eq!(truncate("a\x1b", 1), "a\x1b");
}

#[test]
fn tab_advances_to_next_stop() {
	assert_eq!(truncate("ab\tc", 9), "ab\tc");
	assert_eq!(truncate("ab\tc", 8), "ab\t");
	assert_eq!(truncate("ab\tc", 7), "ab");
	assert_eq!(truncate("abcdefgh\tx", 17), "abcdefgh\tx");
}

#[test]
fn wide_character_never_straddles_the_edge() {
	assert_eq!(truncate("a\u{4e2d}b", 2), "a");
	assert_eq!(truncate("a\u{4e2d}b", 3), "a\u{4e2d}");
}

#[test]
fn zero_width_character_is_free() {
	assert_eq!(truncate("e\u{301}x", 1), "e\u{301}");
}
