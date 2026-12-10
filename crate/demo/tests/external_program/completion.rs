use crate::scratch::{Scratch, text};

#[test]
fn completion_env_prints_candidates() {
	let scratch = Scratch::new();
	let assert = scratch
		.demo()
		.env("COMPLETE", "bash")
		.env("_CLAP_COMPLETE_INDEX", "1")
		.env("_CLAP_IFS", "\n")
		.args(["--", "demo", "d"])
		.assert()
		.success();
	assert_eq!(text(&assert.get_output().stdout), "doctor");
	assert!(!scratch.app_root().exists());
}
