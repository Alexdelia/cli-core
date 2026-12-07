use std::fs;

use rustix::process::Pid;

pub(super) fn first_child(leader: Pid) -> Option<Pid> {
	let raw = leader.as_raw_pid();
	fs::read_to_string(format!("/proc/{raw}/task/{raw}/children"))
		.ok()
		.and_then(|text| text.split_whitespace().find_map(|word| word.parse().ok()))
		.and_then(Pid::from_raw)
}
