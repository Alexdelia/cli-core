use app::test_support::paused_runtime::paused_runtime;
use clock::SystemClock;
use proc::Program;
use proc::test_support::scripted_child::ScriptedChild;
use proc::test_support::scripted_runner::ScriptedRunner;

use crate::bare_run::{BareEnd, bare_run};

pub(crate) fn ended(program: &Program, child: ScriptedChild) -> BareEnd {
	let argv = program.invocation().argv;
	let argument_list: Vec<&str> = argv.iter().map(String::as_str).collect();
	let runner = ScriptedRunner::default().child(&argument_list, child);
	let clock = SystemClock::start();
	paused_runtime()
		.unwrap()
		.block_on(bare_run(&runner, program, &clock))
		.ok()
		.unwrap()
}
