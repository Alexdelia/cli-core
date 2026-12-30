use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use jiff::Timestamp;

use crate::event::{Event, Record, RunHeader, decode};
use crate::run_file_name::EVENT_FILE_NAME;

pub(crate) fn run_header(run_dir: &Path) -> Option<RunHeader> {
	let Event::RunStarted(header) = first_record(run_dir)?.event else {
		return None;
	};
	Some(header)
}

pub(super) fn run_start(run_dir: &Path) -> Option<Timestamp> {
	first_record(run_dir).map(|record| record.at)
}

fn first_record(run_dir: &Path) -> Option<Record> {
	let first_line = File::open(run_dir.join(EVENT_FILE_NAME))
		.and_then(|file| {
			let mut first_line = String::new();
			BufReader::new(file)
				.read_line(&mut first_line)
				.map(|_| first_line)
		})
		.ok()?;
	decode(first_line.trim_end()).ok()
}
