use std::path::Path;

use super::{LineShape, log_pointer};
use crate::label;
use crate::test_support::shown::{markup_line, plain_line};

fn pointer(shown: u64, total: u64, shape: LineShape) -> String {
	plain_line(&log_pointer(
		&label!("build"),
		Path::new("/run/build.log"),
		shown,
		total,
		shape,
	))
}

#[test]
fn terminal_pointer_to_a_whole_log_is_the_path() {
	assert_eq!(pointer(3, 3, LineShape::Terminal), "/run/build.log");
}

#[test]
fn terminal_pointer_to_a_cut_log_counts_each_shown_line() {
	assert_eq!(
		pointer(500, 600, LineShape::Terminal),
		"/run/build.log\t500/600"
	);
}

#[test]
fn log_pointer_is_the_label_an_equals_and_the_log() {
	assert_eq!(
		pointer(500, 600, LineShape::Log),
		"build = /run/build.log 500/600"
	);
	assert_eq!(pointer(3, 3, LineShape::Log), "build = /run/build.log");
}

#[test]
fn log_pointer_sigil_and_count_each_a_resource() {
	let line = log_pointer(
		&label!("build"),
		Path::new("/run/build.log"),
		500,
		600,
		LineShape::Log,
	);
	assert_eq!(
		markup_line(&line),
		"{label}build{/} {separator}={/} {path.log}/run/build.log{/} {count}500{/}{separator}/{/}{tally}600{/}"
	);
}
