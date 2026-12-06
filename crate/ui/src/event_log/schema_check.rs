use serde::Deserialize;

use super::event_file_error::EventFileError;
use crate::event::{SCHEMA, SUPPORTED_SCHEMA_LIST};

#[derive(Deserialize)]
struct HeaderProbe {
	schema: u32,
}

#[derive(Deserialize)]
struct SchemaProbe {
	event: StartedProbe,
}

#[derive(Deserialize)]
struct StartedProbe {
	run_started: HeaderProbe,
}

pub(super) fn check_schema(first_line: Option<&str>) -> Result<(), EventFileError> {
	let found = first_line
		.and_then(|line| serde_json::from_str::<SchemaProbe>(line).ok())
		.ok_or(EventFileError::Decode { line: 1 })?
		.event
		.run_started
		.schema;
	if SUPPORTED_SCHEMA_LIST.contains(&found) {
		Ok(())
	} else {
		Err(EventFileError::Schema {
			expected: SCHEMA,
			found,
		})
	}
}
