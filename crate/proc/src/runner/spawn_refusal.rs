use ui::{Prose, prose, resource};

use super::{SpawnError, SpawnErrorKind};
use crate::launcher::{LauncherRefusal, launcher_help};

#[must_use]
pub fn spawn_refusal_prose(argv: &[String], error: &SpawnError) -> Prose {
	let argument_list: Vec<&str> = argv.iter().map(String::as_str).collect();
	let command = resource::command(&argument_list);
	if error.kind == SpawnErrorKind::Unrecorded {
		return prose!("no recorded run of {}", command);
	}
	if let Some(refusal) = LauncherRefusal::of(error) {
		return refusal.prose(&command);
	}
	prose!(
		"cannot run {}: {}",
		command,
		resource::io_error(&error.source)
	)
}

#[must_use]
pub fn spawn_refusal_help(error: &SpawnError) -> Option<Prose> {
	(error.kind == SpawnErrorKind::LauncherMissing).then(launcher_help)
}
