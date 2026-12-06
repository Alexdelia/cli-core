use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

use crate::run_file_name::EVENT_FILE_NAME;

pub(super) type EventOpener = dyn Fn(&Path) -> io::Result<Box<dyn Write + Send>>;

pub(super) fn create_event_file(run_dir: &Path) -> io::Result<Box<dyn Write + Send>> {
	OpenOptions::new()
		.create_new(true)
		.append(true)
		.open(run_dir.join(EVENT_FILE_NAME))
		.map(|file| -> Box<dyn Write + Send> { Box::new(file) })
}
