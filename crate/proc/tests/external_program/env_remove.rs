use std::env;

use proc::{Finished, Program};
use ui::{Event, Record, label};

use crate::real_session::{RealRun, bash, real_session};

const PROBE: &str = "echo \"home:${HOME-unset}\"";

fn probed(edit: impl FnOnce(Program) -> Program) -> RealRun<Finished> {
	assert!(env::var_os("HOME").is_some(), "the parent must have HOME");
	real_session(async |session| {
		let program = edit(bash(PROBE).capture_stdout());
		session.run(label!("bash"), None, program).await.unwrap()
	})
}

fn removed_list(record_list: &[Record]) -> Vec<String> {
	record_list
		.iter()
		.find_map(|record| {
			if let Event::TaskStarted {
				command: _command,
				invocation: Some(invocation),
				label: _label,
				transform: _transform,
			} = record.event.clone()
			{
				Some(invocation.env_removed)
			} else {
				None
			}
		})
		.unwrap()
}

#[test]
fn removed_name_is_not_inherited_and_is_recorded() {
	let run = probed(|program| program.env_remove("HOME"));
	assert_eq!(run.value.stdout, b"home:unset\n");
	assert_eq!(removed_list(&run.record_list), ["HOME"]);
}

#[test]
fn name_set_after_its_removal_reaches_the_child() {
	let run = probed(|program| program.env_remove("HOME").env("HOME", "/given"));
	assert_eq!(run.value.stdout, b"home:/given\n");
	assert_eq!(removed_list(&run.record_list), Vec::<String>::new());
}
