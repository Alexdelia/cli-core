use crate::program::{Program, Wiring};
use crate::test_support::scripted_child::ScriptedChild;
use crate::test_support::scripted_runner::ScriptedRunner;
use std::time::Duration;
use ui::{ChildExit, Fragment, Stream, label, resource};

pub(crate) const EXIT: Duration = Duration::from_mins(1);

pub(crate) const DRAWN: &[u8] = b"\x1b[1mhi\x1b[0m\r\n";

pub(crate) fn front() -> ScriptedChild {
	ScriptedChild::default()
		.raw(Duration::ZERO, DRAWN)
		.chunk(Duration::ZERO, Stream::Stdout, &["\x1b[1mhi\x1b[0m\r"])
		.exit(EXIT, Some(ChildExit::Code(0)))
}

pub(crate) fn passthrough() -> Program {
	Program::new("npm", "/").passthrough()
}

pub(crate) fn wiring_list(runner: &ScriptedRunner) -> Vec<Wiring> {
	runner
		.spawned_list()
		.into_iter()
		.map(|(program, _)| program.wiring())
		.collect()
}

pub(crate) fn question() -> Vec<Fragment> {
	vec![resource::label(label!("close"))]
}
