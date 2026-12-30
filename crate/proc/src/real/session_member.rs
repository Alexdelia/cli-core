use super::live_process::{LiveProcess, ProcessIdentity};

pub(super) fn session_leader(
	launcher: u32,
	process_list: &[LiveProcess],
) -> Option<ProcessIdentity> {
	let by_pid = process_list
		.iter()
		.find(|process| process.identity.pid == launcher);
	let forked = process_list
		.iter()
		.find(|process| process.parent == launcher && process.leads_session());
	by_pid
		.filter(|process| process.leads_session())
		.or(forked)
		.map(|process| process.identity)
}

pub(super) fn with_descendant_list(
	process_list: &[LiveProcess],
	is_root: impl Fn(&LiveProcess) -> bool,
) -> Vec<LiveProcess> {
	let (mut found_list, mut rest): (Vec<LiveProcess>, Vec<LiveProcess>) =
		process_list.iter().copied().partition(is_root);
	let mut next = 0;
	while let Some(parent) = found_list.get(next).map(|process| process.identity.pid) {
		let (child_list, other_list): (Vec<LiveProcess>, Vec<LiveProcess>) = rest
			.into_iter()
			.partition(|process| process.parent == parent);
		found_list.extend(child_list);
		rest = other_list;
		next = next.saturating_add(1);
	}
	found_list
}
