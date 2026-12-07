use crate::program::{Program, UninheritedEnv, uninherited_name_list};

fn demo_list() -> UninheritedEnv {
	UninheritedEnv::new(&["DEMO_SECRET", "DEMO_TOKEN"])
}

#[test]
fn uninherited_name_list_skips_a_name_the_program_sets() {
	let program = Program::new("demo", "/").env("DEMO_SECRET", "demo-value");
	assert_eq!(
		uninherited_name_list(demo_list(), &program).collect::<Vec<_>>(),
		["DEMO_TOKEN"]
	);
}

#[test]
fn uninherited_name_list_keeps_every_name_the_program_leaves_alone() {
	let program = Program::new("demo", "/").env("OTHER", "demo-value");
	assert_eq!(
		uninherited_name_list(demo_list(), &program).collect::<Vec<_>>(),
		["DEMO_SECRET", "DEMO_TOKEN"]
	);
}

#[test]
fn none_uninherits_nothing() {
	let program = Program::new("demo", "/");
	assert_eq!(
		uninherited_name_list(UninheritedEnv::NONE, &program).count(),
		0
	);
}

#[test]
fn new_keeps_its_name_list() {
	assert_eq!(demo_list().name_list(), ["DEMO_SECRET", "DEMO_TOKEN"]);
}
