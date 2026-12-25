use super::live::ActiveLine;

#[derive(Clone, Debug)]
pub(crate) struct LiveWindow {
	pub folded_waiting_count: usize,
	pub line_list: Vec<ActiveLine>,
}

impl LiveWindow {
	pub(crate) fn fit(line_list: Vec<ActiveLine>, row_count: usize) -> Self {
		if line_list.len() <= row_count {
			return Self {
				folded_waiting_count: 0,
				line_list,
			};
		}
		let waiting_count = line_list.iter().filter(|line| line.is_waiting()).count();
		let running_count = line_list.len().saturating_sub(waiting_count);
		let room = row_count.saturating_sub(usize::from(waiting_count > 0));
		let waiting_room = room.saturating_sub(running_count);
		Self {
			folded_waiting_count: waiting_count.saturating_sub(waiting_room),
			line_list: last_running_and_first_waiting(
				line_list,
				running_count.saturating_sub(room),
				waiting_room,
			),
		}
	}
}

fn last_running_and_first_waiting(
	line_list: Vec<ActiveLine>,
	clipped_running_count: usize,
	waiting_room: usize,
) -> Vec<ActiveLine> {
	let mut running_index = 0_usize;
	let mut waiting_index = 0_usize;
	line_list
		.into_iter()
		.filter(|line| {
			if line.is_waiting() {
				waiting_index = waiting_index.saturating_add(1);
				waiting_index <= waiting_room
			} else {
				running_index = running_index.saturating_add(1);
				running_index > clipped_running_count
			}
		})
		.collect()
}
