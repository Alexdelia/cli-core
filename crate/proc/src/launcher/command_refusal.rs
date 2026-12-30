use std::env;
use std::ffi::OsStr;
use std::path::Path;

use ui::{Prose, prose, resource};

use super::executable_lookup::resolve;
use super::script_interpreter::missing_interpreter;
use crate::runner::{SpawnError, spawn_refusal_prose};

pub(super) fn command_refusal(executable: &OsStr, error: &SpawnError) -> Prose {
	let search_path = env::var_os("PATH").unwrap_or_default();
	let script = resolve(Path::new(executable), Path::new(""), &search_path).path;
	let name = executable.to_string_lossy();
	missing_interpreter(&script).map_or_else(
		|| spawn_refusal_prose(&[name.clone().into_owned()], error),
		|interpreter| {
			prose!(
				"cannot run {}: its interpreter {} is missing",
				resource::command(&[&name]),
				resource::path::file(&interpreter)
			)
		},
	)
}
