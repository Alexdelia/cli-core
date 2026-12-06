use crate::event::TerminalSize;

pub(super) fn window_row_count(size: TerminalSize, running_count: usize) -> usize {
	let share_count = running_count.max(1);
	usize::from(size.rows)
		.saturating_sub(share_count)
		.checked_div(share_count)
		.unwrap_or_default()
}
