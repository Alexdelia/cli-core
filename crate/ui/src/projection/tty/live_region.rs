use std::borrow::Cow;

use super::fit_line::fit_line;
use super::window::window_row_count;
use crate::layout;
use crate::projection::RunState;
use crate::serializer::Ansi;
use crate::styled_line::StyledLine;

pub(super) fn live_line_list(state: &RunState, serializer: &Ansi) -> Vec<String> {
	let running_list = state.running_list();
	let window = state
		.size()
		.map(|size| window_row_count(size, running_list.len()));
	let mut line_list: Vec<Cow<'_, StyledLine>> = Vec::new();
	for (id, task) in running_list
		.iter()
		.filter_map(|&id| state.task(id).map(|task| (id, task)))
	{
		line_list.push(Cow::Owned(layout::task_running(
			task.label(),
			task.command(),
			state.elapsed(id),
		)));
		let mut tail = state.tail(id);
		tail.extend(state.partial_list(id));
		let hidden = window.map_or(0, |row_count| tail.len().saturating_sub(row_count));
		line_list.extend(tail.into_iter().skip(hidden).map(Cow::Borrowed));
	}
	let size = state.size();
	let clipped = size.map_or(0, |known| {
		line_list.len().saturating_sub(usize::from(known.rows))
	});
	let col_count = size.map(|known| usize::from(known.cols));
	line_list
		.into_iter()
		.skip(clipped)
		.map(|line| fit_line(serializer, &line, col_count))
		.collect()
}
