use std::cell::Cell;

use super::live_run::{live_run, long_run};
use crate::event_log::{render_report, render_run};
use crate::test_support::captured::captured;
use crate::test_support::preset_mode::TTY;
use crate::test_support::private_root::private_root;

#[test]
fn interrupt_before_the_first_chunk_renders_nothing() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, _live_out, _live_err) = live_run(&root, TTY, Some((8, 40)));
	let mut replay = captured(None);
	render_run(&run_dir, &mut replay.stdio, TTY, false, &|| true).unwrap();
	render_report(&run_dir, &mut replay.stdio, TTY, false, &|| true).unwrap();
	assert_eq!(replay.out.text().unwrap(), "");
	assert_eq!(replay.err.text().unwrap(), "");
}

#[test]
fn interrupt_at_a_chunk_boundary_stops_and_erases_the_live_region() {
	let tmp = tempfile::tempdir().unwrap();
	let root = private_root(&tmp).unwrap();
	let (run_dir, live_out) = long_run(&root);
	let check_count = Cell::new(0_u32);
	let interrupted = || {
		check_count.set(check_count.get().saturating_add(1));
		check_count.get() > 1
	};
	let mut replay = captured(Some((8, 40)));
	render_run(&run_dir, &mut replay.stdio, TTY, false, &interrupted).unwrap();
	let shown = replay.out.text().unwrap();
	assert_eq!(check_count.get(), 2);
	assert_ne!(shown, "");
	assert!(shown.len() < live_out.len());
	let half = shown.get(..shown.len().checked_div(2).unwrap()).unwrap();
	assert!(live_out.starts_with(half));
	assert!(shown.ends_with("\x1b[J"));
}
