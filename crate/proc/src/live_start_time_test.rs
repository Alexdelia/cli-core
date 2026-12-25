use std::process;

use crate::live_start_time;
use crate::live_start_time::{stat_field_list, stat_start_time};

const ABOVE_PID_MAX: u32 = 1 << 22;

fn stat(state: &str, start: &str) -> String {
	format!("42 (a) b) {state} 1 42 42 0 -1 4194304 0 0 0 0 0 0 0 0 20 0 1 0 {start} 0 0")
}

#[test]
fn own_process_has_a_start_time() {
	assert!(live_start_time(process::id()).is_some());
}

#[test]
fn absent_process_has_none() {
	assert_eq!(live_start_time(ABOVE_PID_MAX), None);
}

#[test]
fn start_time_is_field_22_after_the_last_parenthesis() {
	assert_eq!(
		stat_start_time(&stat_field_list(&stat("S", "12345"))),
		Some(12345)
	);
	assert_eq!(stat_start_time(&stat_field_list(&stat("R", "7"))), Some(7));
}

#[test]
fn ended_or_malformed_process_has_none() {
	for text in [
		stat("Z", "12345"),
		stat("X", "12345"),
		stat("S", "x"),
		"42 (a) S 1".to_owned(),
		"42 (a)".to_owned(),
		"garbage".to_owned(),
	] {
		assert_eq!(stat_start_time(&stat_field_list(&text)), None, "{text}");
	}
}
