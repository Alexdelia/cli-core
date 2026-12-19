use crate::test_support::{FakeClock, FakeExecutor, RecordingSink, lane, runner};

#[test]
fn a_runner_debug_names_its_run_and_lanes() {
	let clock = FakeClock::new();
	let executor = FakeExecutor::new();
	let mut sink = RecordingSink::default();
	let runner = runner(
		"run-debug",
		vec![lane("lane-0", "lane-0")],
		&executor,
		&clock,
		&mut sink,
	);
	let debug = format!("{runner:?}");
	assert!(debug.starts_with("Runner { run_id: RunId(\"run-debug\")"));
	assert!(debug.contains("lane-0"));
}
