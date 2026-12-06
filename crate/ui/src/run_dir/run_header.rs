use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use crate::event::{Event, RunHeader, decode};
use crate::run_file_name::EVENT_FILE_NAME;

pub(crate) fn run_header(run_dir: &Path) -> Option<RunHeader> {
	let first_line = File::open(run_dir.join(EVENT_FILE_NAME))
		.and_then(|file| {
			let mut first_line = String::new();
			BufReader::new(file)
				.read_line(&mut first_line)
				.map(|_| first_line)
		})
		.ok()?;
	let Event::RunStarted(header) = decode(first_line.trim_end()).ok()?.event else {
		return None;
	};
	Some(header)
}
