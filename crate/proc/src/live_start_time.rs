use std::fs;

const STATE_INDEX: usize = 0;
const START_TIME_INDEX: usize = 19;
const ENDED_STATE_LIST: [&str; 2] = ["Z", "X"];

#[must_use]
pub fn live_start_time(pid: u32) -> Option<u64> {
	fs::read_to_string(format!("/proc/{pid}/stat"))
		.ok()
		.as_deref()
		.and_then(stat_start_time)
}

pub(crate) fn stat_start_time(stat: &str) -> Option<u64> {
	let (_, after_name) = stat.rsplit_once(')')?;
	let field_list: Vec<&str> = after_name.split_whitespace().collect();
	let state = field_list.get(STATE_INDEX)?;
	if ENDED_STATE_LIST.contains(state) {
		return None;
	}
	field_list.get(START_TIME_INDEX)?.parse().ok()
}
