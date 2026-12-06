use super::window::window_row_count;
use crate::event::TerminalSize;

const fn size(row_count: u16) -> TerminalSize {
	TerminalSize {
		cols: 80,
		rows: row_count,
	}
}

#[test]
fn running_task_shares_row_below_its_start_line() {
	assert_eq!(window_row_count(size(24), 1), 23);
	assert_eq!(window_row_count(size(7), 2), 2);
	assert_eq!(window_row_count(size(8), 3), 1);
	assert_eq!(window_row_count(size(3), 3), 0);
	assert_eq!(window_row_count(size(2), 3), 0);
}

#[test]
fn tiny_terminal_hides_window() {
	assert_eq!(window_row_count(size(1), 1), 0);
	assert_eq!(window_row_count(size(0), 1), 0);
}

#[test]
fn no_running_task_counts_as_one() {
	assert_eq!(window_row_count(size(5), 0), 4);
}
