use std::fs;
use std::io;
use std::path::Path;

use crate::event::{Event, Record, decode};
use crate::run_file_name::EVENT_FILE_NAME;

pub fn event_list(run_dir: &Path) -> io::Result<Vec<Event>> {
	recorded(run_dir)
		.map(|record_list| record_list.into_iter().map(|record| record.event).collect())
}

fn decoded(text: &str) -> io::Result<Vec<Record>> {
	text.lines()
		.map(|line| decode(line).map_err(io::Error::other))
		.collect()
}

pub fn recorded(run_dir: &Path) -> io::Result<Vec<Record>> {
	let text = fs::read_to_string(run_dir.join(EVENT_FILE_NAME))?;
	decoded(&text)
}
