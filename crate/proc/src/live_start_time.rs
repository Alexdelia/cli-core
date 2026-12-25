use std::fs;

const STATE_INDEX: usize = 0;
const START_TIME_INDEX: usize = 19;
const ENDED_STATE_LIST: [&str; 2] = ["Z", "X"];

#[must_use]
pub fn live_start_time(pid: u32) -> Option<u64> {
	let stat = process_stat(pid)?;
	stat_start_time(&stat_field_list(&stat))
}

pub(crate) fn process_stat(pid: u32) -> Option<String> {
	fs::read(format!("/proc/{pid}/stat"))
		.ok()
		.map(|stat| String::from_utf8_lossy(&stat).into_owned())
}

pub(crate) fn stat_field_list(stat: &str) -> Vec<&str> {
	stat.rsplit_once(')')
		.map_or_default(|(_, after_name)| after_name.split_whitespace().collect())
}

pub(crate) fn stat_start_time(field_list: &[&str]) -> Option<u64> {
	let state = field_list.get(STATE_INDEX)?;
	if ENDED_STATE_LIST.contains(state) {
		return None;
	}
	field_list.get(START_TIME_INDEX)?.parse().ok()
}
