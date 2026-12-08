use proc::{Program, SpawnErrorKind, UninheritedEnv};

use crate::main_entry::detacher;

#[test]
fn detacher_refuses_a_missing_program_without_spawning() {
	let error =
		detacher(UninheritedEnv::NONE)(&Program::new("demo-no-such-program", "/")).unwrap_err();
	assert_eq!(error.kind, SpawnErrorKind::NotFound);
}
