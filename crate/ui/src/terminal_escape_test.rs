use crate::terminal_escape::erase_live_region;

#[test]
fn erase_moves_to_first_live_line_then_clears_below() {
	assert_eq!(erase_live_region(0), "");
	assert_eq!(erase_live_region(1), "\r\x1b[J");
	assert_eq!(erase_live_region(4), "\x1b[3F\x1b[J");
}
