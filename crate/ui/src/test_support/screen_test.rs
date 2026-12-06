use super::screen::{expand_tab, wrapped_row_list};

#[test]
fn empty_line_wraps_to_one_empty_row() {
	assert_eq!(wrapped_row_list("", 80), [String::new()]);
}

#[test]
fn tab_expands_to_the_next_stop_before_wrapping() {
	assert_eq!(expand_tab("ab\tc"), "ab      c");
	assert_eq!(wrapped_row_list("ab\tc", 4), ["ab  ", "    ", "c"]);
}
