use std::io;
use std::path::Path;

use super::run_filter::RunFilter;
use super::run_header::run_header;
use super::run_name_list::run_id_list;
use super::run_summary::{RunSummary, run_summary};

pub fn run_list(root: &Path, filter: &RunFilter, limit: usize) -> io::Result<Vec<RunSummary>> {
	Ok(run_id_list(root)?
		.into_iter()
		.filter(|id| filter.accepts_process(id))
		.filter_map(|id| {
			let header = run_header(&root.join(id.to_string()))?;
			filter
				.scope
				.accepts(header.scope.as_ref())
				.then(|| run_summary(root, &id, header))
		})
		.take(limit)
		.collect())
}
