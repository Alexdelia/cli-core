use std::path::Path;

use crate::fragment::Fragment;
use crate::resource::{self, Command, Label};

pub(super) fn shown_label_and_command(label: &Label, command: Option<&Command>) -> Vec<Fragment> {
	let shown_label = (!names_the_program(label, command)).then(|| resource::label(label.clone()));
	shown_label
		.into_iter()
		.chain(command.cloned().map(Fragment::from))
		.collect()
}

pub(super) fn names_the_program(label: &Label, command: Option<&Command>) -> bool {
	command
		.and_then(|given| given.argv.first())
		.and_then(|program| Path::new(program).file_name())
		.is_some_and(|name| name == label.as_str())
}
