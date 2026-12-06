use std::io;
use std::path::Path;

use super::entry::dir_name_list;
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
	run_list
		.sort_by(|left, right| (right.0.timestamp(), &right.1).cmp(&(left.0.timestamp(), &left.1)));
	Ok(run_list)
}
