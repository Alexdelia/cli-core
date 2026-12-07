use ui::{Prose, prose, resource};

use super::{SpawnError, SpawnErrorKind};

#[must_use]
pub fn spawn_refusal_prose(argv: &[String], error: &SpawnError) -> Prose {
	let argument_list: Vec<&str> = argv.iter().map(String::as_str).collect();
	let command = resource::command(&argument_list);
	if error.kind == SpawnErrorKind::Unrecorded {
		prose!("no recorded run of {}", command)
	} else {
		prose!(
			"cannot run {}: {}",
			command,
			resource::io_error(&error.source)
		)
	}
}
