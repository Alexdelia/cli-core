use std::collections::BTreeSet;

use crate::Fragment;

pub(super) fn leaf_path_violation_list(
	sample_list: &[(&str, Fragment)],
	leaf_path_list: &[&str],
) -> Vec<String> {
	let sampled_path_set: BTreeSet<&str> =
		sample_list.iter().map(|sample| sample.1.path()).collect();
	let listed_path_set: BTreeSet<&str> = leaf_path_list.iter().copied().collect();
	let shared = shared_path_set(leaf_path_list)
		.into_iter()
		.map(|path| format!("{path} is the path of two leaves"));
	let unlisted = sampled_path_set
		.difference(&listed_path_set)
		.map(|path| format!("{path} is sampled but not a listed leaf"));
	let unsampled = listed_path_set
		.difference(&sampled_path_set)
		.map(|path| format!("{path} is a listed leaf without a sample"));
	shared.chain(unlisted).chain(unsampled).collect()
}

fn shared_path_set<'path>(leaf_path_list: &[&'path str]) -> BTreeSet<&'path str> {
	let mut seen = BTreeSet::new();
	leaf_path_list
		.iter()
		.copied()
		.filter(|path| !seen.insert(*path))
		.collect()
}
