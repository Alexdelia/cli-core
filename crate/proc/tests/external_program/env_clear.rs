use std::collections::BTreeSet;
use std::env;

use ui::{TaskOutcome, label};

use crate::real_session::{bash, real_session};

const SHELL_ADDED_NAME_LIST: [&str; 3] = ["PWD", "SHLVL", "_"];

#[test]
fn env_clear_child_sees_only_given() {
	let path = env::var("PATH").unwrap();
	let probe_path = path.clone();
	let run = real_session(async |session| {
		let program = bash("env")
			.env_clear()
			.env("A", "1")
			.env("PATH", probe_path)
			.capture_stdout();
		session.run(label!("bash"), None, program).await.unwrap()
	});
	assert_eq!(run.value.outcome, TaskOutcome::Passed);
	let text = String::from_utf8(run.value.stdout).unwrap();
	let given: BTreeSet<&str> = text
		.lines()
		.filter(|line| {
			line.split_once('=')
				.is_none_or(|(name, _)| !SHELL_ADDED_NAME_LIST.contains(&name))
		})
		.collect();
	let path_line = format!("PATH={path}");
	assert_eq!(given, BTreeSet::from(["A=1", path_line.as_str()]));
}
