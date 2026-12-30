use std::cmp::Reverse;
use std::io;
use std::path::Path;

use super::entry::dir_name_list;
use super::run_header::run_start;
use super::run_id::RunId;

pub fn run_id_list(root: &Path) -> io::Result<Vec<RunId>> {
	Ok(run_named_list(root)?
		.into_iter()
		.map(|(id, _)| id)
		.collect())
}

pub fn run_name_list(root: &Path) -> io::Result<Vec<String>> {
	Ok(run_named_list(root)?
		.into_iter()
		.map(|(_, name)| name)
		.collect())
}

fn run_named_list(root: &Path) -> io::Result<Vec<(RunId, String)>> {
	let mut run_list: Vec<(RunId, String)> = dir_name_list(root)?
		.into_iter()
		.filter_map(|name| name.into_string().ok())
		.filter_map(|name| Some((name.parse::<RunId>().ok()?, name)))
		.collect();
	run_list.sort_by_key(|run| Reverse(run.0.timestamp()));
	for same_second in
		run_list.chunk_by_mut(|left, right| left.0.timestamp() == right.0.timestamp())
	{
		same_second.sort_by_cached_key(|run| {
			let start = run_start(&root.join(&run.1));
			Reverse((start, run.0.number_pair(), run.1.clone()))
		});
	}
	Ok(run_list)
}
