use std::collections::{BTreeMap, BTreeSet};

use super::live_process::LiveProcess;

pub(super) fn child_group_first(process_list: &[LiveProcess]) -> Vec<u32> {
	let mut parent_map = parent_group_map(process_list);
	let mut order = Vec::new();
	while !parent_map.is_empty() {
		let parent_set: BTreeSet<u32> = parent_map.values().flatten().copied().collect();
		let childless_list: Vec<u32> = parent_map
			.keys()
			.copied()
			.filter(|group| !parent_set.contains(group))
			.collect();
		if childless_list.is_empty() {
			order.extend(parent_map.into_keys());
			break;
		}
		parent_map.retain(|group, _| !childless_list.contains(group));
		order.extend(childless_list);
	}
	order
}

fn parent_group_map(process_list: &[LiveProcess]) -> BTreeMap<u32, BTreeSet<u32>> {
	let group_map: BTreeMap<u32, u32> = process_list
		.iter()
		.map(|process| (process.identity.pid, process.group))
		.collect();
	let mut parent_map = BTreeMap::<u32, BTreeSet<u32>>::new();
	for process in process_list {
		let parent_set = parent_map.entry(process.group).or_default();
		parent_set.extend(
			group_map
				.get(&process.parent)
				.filter(|group| **group != process.group),
		);
	}
	parent_map
}
