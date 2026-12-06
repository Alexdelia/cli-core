use std::fs;
use std::time::{Duration, Instant};

use assert_cmd::{Command, cargo_bin_cmd};
use tempfile::TempDir;

fn fake_tool() -> Command {
	let mut command = cargo_bin_cmd!("fake-tool");
	let _: &mut Command = command.arg("lines");
	command
}

#[test]
fn line_writes_count_and_report() {
	let dir = TempDir::new().unwrap();
	let report_path = dir.path().join("report.json");
	drop(
		fake_tool()
			.args(["--count", "3", "--report"])
			.arg(&report_path)
			.assert()
			.success()
			.stdout("line 1\nline 2\nline 3\n"),
	);
	let report: serde_json::Value =
		serde_json::from_str(&fs::read_to_string(&report_path).unwrap()).unwrap();
	let elapsed_us = report["elapsed_us"].as_u64().expect("elapsed_us");
	let max_write_us = report["max_write_us"].as_u64().expect("max_write_us");
	assert!(max_write_us <= elapsed_us, "{report}");
	assert_eq!(report.as_object().map(serde_json::Map::len), Some(2));
}

#[test]
fn paced_line_takes_its_time() {
	let start = Instant::now();
	let output = fake_tool()
		.args(["--count", "2000", "--rate", "10000"])
		.assert()
		.success();
	let elapsed = start.elapsed();
	assert_eq!(
		output
			.get_output()
			.stdout
			.split(|byte| *byte == b'\n')
			.count(),
		2001
	);
	assert!(elapsed >= Duration::from_millis(200), "{elapsed:?}");
}

#[test]
fn zero_rate_is_a_usage_error() {
	drop(
		fake_tool()
			.args(["--count", "1", "--rate", "0"])
			.assert()
			.code(2_i32)
			.stdout(""),
	);
}
