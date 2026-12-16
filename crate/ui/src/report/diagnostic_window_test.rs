use super::{DiagnosticWindow, ReportConfig};

fn config(all: bool, diagnostic_limit: usize) -> ReportConfig {
	ReportConfig {
		all,
		detail_block_limit: 32,
		detail_line_limit: 20,
		diagnostic_limit,
		verbose: false,
	}
}

#[test]
fn default_keeps_the_cap_and_counts_the_remainder() {
	let window = DiagnosticWindow::new(config(false, 32));
	let selected = window.select((1_u32..=40).collect(), (1_u32..=3).collect());
	assert_eq!(selected.failing.shown.len(), 32);
	assert_eq!(selected.failing.hidden, 8);
	assert_eq!(selected.untouched, Vec::<u32>::new());
}

#[test]
fn default_drops_untouched_without_consuming_failing_cap() {
	let window = DiagnosticWindow::new(config(false, 2));
	let selected = window.select(vec![1_u32, 2], vec![3_u32, 4, 5]);
	assert_eq!(selected.failing.shown, [1_u32, 2]);
	assert_eq!(selected.failing.hidden, 0);
	assert_eq!(selected.untouched, Vec::<u32>::new());
}

#[test]
fn all_lifts_the_cap_and_keeps_untouched() {
	let window = DiagnosticWindow::new(config(true, 2));
	let selected = window.select((1_u32..=5).collect(), vec![10_u32, 11, 12]);
	assert_eq!(selected.failing.shown, [1_u32, 2, 3, 4, 5]);
	assert_eq!(selected.failing.hidden, 0);
	assert_eq!(selected.untouched, [10_u32, 11, 12]);
}

#[test]
fn runner_notices_are_not_part_of_the_window() {
	let window = DiagnosticWindow::new(config(false, 1));
	let selected = window.select(vec!["diagnostic"], vec!["untouched"]);
	assert_eq!(selected.failing.shown, ["diagnostic"]);
	assert_eq!(selected.failing.hidden, 0);
	assert_eq!(selected.untouched, Vec::<&str>::new());
}

#[test]
fn untouched_visibility_and_limit_are_exposed() {
	let default = DiagnosticWindow::new(config(false, 32));
	assert!(!default.untouched_visible());
	assert_eq!(default.failing_limit(), Some(32));
	let all = DiagnosticWindow::new(config(true, 32));
	assert!(all.untouched_visible());
	assert_eq!(all.failing_limit(), None);
}
