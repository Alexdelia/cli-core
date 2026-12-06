use std::fs;
use std::path::Path;

use super::event_file_error::EventFileError;
use super::schema_check::check_schema;
use crate::event::{Record, decode};

#[derive(Debug)]
pub struct EventFile {
	text: String,
}

impl EventFile {
	pub fn read(event_file: &Path) -> Result<Self, EventFileError> {
		let text = fs::read_to_string(event_file).map_err(EventFileError::Read)?;
		check_schema(complete_line_list(&text).next())?;
		Ok(Self { text })
	}

	pub fn record_list(&self) -> impl Iterator<Item = Result<Record, EventFileError>> {
		(1..)
			.zip(complete_line_list(&self.text))
			.map(|(line, text)| decode(text).ok().ok_or(EventFileError::Decode { line }))
	}
}

fn complete_line_list(text: &str) -> impl Iterator<Item = &str> {
	text.split_inclusive('\n')
		.filter_map(|line| line.strip_suffix('\n'))
}
